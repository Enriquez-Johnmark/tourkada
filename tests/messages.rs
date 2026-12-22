use app::actions::conversations;
use app::jobs::{AlertOffice, SendAnswer};
use app::mail::{ConversationMail, OneTimeCode, StaffAlert};
use app::models::{
    AuditLog, Booking, Conversation, ConversationMessage, ConversationStatus, Guest, GuestEmailStatus, MessageKind,
    User,
};
use app::tenancy::{self, Tenant};
use app::testing::{isla_verde, red_carabao};
use laravel::mail::{self, MailFake};
use laravel::model::{create, update};
use laravel::queue::{self, QueueFake};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

struct Office {
    company_id: u64,
    maria: User,
    mail: MailFake,
    queue: QueueFake,
}

async fn office() -> laravel::Result<Office> {
    let mut company = red_carabao().await?;
    update!(company {
        contact_email: "office@red-carabao.test"
    })
    .await?;

    Ok(Office {
        company_id: company.id,
        maria: create!(User::factory() { name: "Maria Manager", email: "maria@red-carabao.test" }).await?,
        mail: mail::fake(),
        queue: queue::fake(),
    })
}

impl Office {
    /// Run every job that waits, however long it would still wait.
    async fn work(&self, app: &Application) {
        for job in self.queue.pushed::<SendAnswer>() {
            app.job(SendAnswer {
                company_id: job.company_id,
                message_id: job.message_id,
            })
            .await
            .assert_succeeded();
        }

        for job in self.queue.pushed::<AlertOffice>() {
            app.job(AlertOffice {
                company_id: job.company_id,
                message_id: job.message_id,
            })
            .await
            .assert_succeeded();
        }
    }

    /// The addresses of the office that were told about a waiting customer.
    fn alerts(&self) -> Vec<String> {
        self.mail
            .sent::<StaffAlert>()
            .iter()
            .flat_map(|mail| {
                mail.to()
                    .iter()
                    .map(|address| address.email().to_owned())
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    fn links(&self) -> Vec<String> {
        self.mail
            .queued::<ConversationMail>()
            .iter()
            .map(|mail| mail.mailable().url.clone())
            .collect()
    }
}

fn question() -> Value {
    json!({
        "name": "Maya Santos",
        "email": "maya@example.com",
        "subject": "Can we bring a dog?",
        "text": "She is small and quiet.",
    })
}

async fn ask(app: &Application) -> TestResponse {
    let response = app.post("/contact").json(question()).await;
    response.assert_redirect_to("/conversation");

    response
}

async fn the_conversation() -> laravel::Result<Conversation> {
    Conversation::query()
        .order_by(Conversation::id.desc())
        .first_or_fail()
        .await
}

async fn answer(app: &Application, office: &Office, id: u64, text: &str) {
    app.post(format!("/messages/{id}/answers"))
        .acting_as(&office.maria)
        .json(json!({ "text": text }))
        .await
        .assert_valid(&[]);
}

#[laravel::test]
async fn a_customer_writes_and_the_office_hears_about_it(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    let asked = ask(&app).await;
    let conversation = the_conversation().await?;
    office.work(&app).await;

    assert!(conversation.is_waiting);
    assert_eq!(office.alerts(), ["office@red-carabao.test"]);

    // Anyone can type a stranger's address, so the email to it repeats nothing they wrote...
    let received = office.mail.queued::<ConversationMail>();
    assert_eq!(received.len(), 1);
    let text = received[0].html().unwrap_or_default().to_owned();
    assert!(!text.contains("small and quiet") && !text.contains("bring a dog") && !text.contains("Maya"));

    app.get("/conversation")
        .with_cookies_from(&asked)
        .await
        .assert_inertia()
        .component("public/Conversation")
        .equals("subject", "Can we bring a dog?")
        .equals("messages.0.kind", "customer")
        .equals("messages.0.body", "She is small and quiet.");

    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first_or_fail().await?;
    let entry = serde_json::to_string(&entry)?;
    assert!(
        entry.contains("conversation_started")
            && !entry.contains("small and quiet")
            && !entry.contains("bring a dog")
            && !entry.contains("maya@")
    );

    Ok(())
}

#[laravel::test]
async fn an_answer_reaches_the_customer_and_a_note_never_does(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    let asked = ask(&app).await;
    let id = the_conversation().await?.id;

    app.post(format!("/messages/{id}/notes"))
        .acting_as(&office.maria)
        .json(json!({ "text": "Ask the boat crew first." }))
        .await
        .assert_valid(&[]);
    assert!(the_conversation().await?.is_waiting, "a note answers nobody");
    answer(&app, &office, id, "Yes, on a leash.").await;
    office.work(&app).await;

    let sent = office.mail.sent::<ConversationMail>();
    assert_eq!(sent.len(), 1);
    let text = sent[0].html().unwrap_or_default().to_owned();
    assert!(text.contains("Yes, on a leash."));
    assert!(!text.contains("boat crew"));
    // A conversation someone answered needs no alert, and whoever answered looks after it...
    assert!(office.alerts().is_empty());
    let conversation = the_conversation().await?;
    assert!(!conversation.is_waiting);
    assert_eq!(conversation.assigned_to, Some(office.maria.id));

    let page = app.get("/conversation").with_cookies_from(&asked).await;
    page.assert_inertia()
        .has_count("messages", 2)
        .equals("messages.1.body", "Yes, on a leash.");
    assert!(!page.text().contains("boat crew") && !page.text().contains("Maria"));

    app.get(format!("/messages/{id}"))
        .acting_as(&office.maria)
        .await
        .assert_inertia()
        .has_count("messages", 3)
        .equals("messages.1.kind", "note")
        .equals("messages.2.email_status", "sent");

    Ok(())
}

#[laravel::test]
async fn an_answer_read_on_the_site_is_not_emailed(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    let asked = ask(&app).await;
    let id = the_conversation().await?.id;
    answer(&app, &office, id, "Yes, on a leash.").await;

    app.travel(5.seconds());
    app.get("/conversation").with_cookies_from(&asked).await.assert_ok();
    office.work(&app).await;

    assert!(office.mail.sent::<ConversationMail>().is_empty());
    let message = ConversationMessage::query()
        .filter(ConversationMessage::kind.eq(MessageKind::Answer))
        .first_or_fail()
        .await?;
    assert_eq!(message.email_status, Some(GuestEmailStatus::Skipped));

    Ok(())
}

#[laravel::test]
async fn an_answer_that_fails_can_be_sent_again(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    ask(&app).await;
    let id = the_conversation().await?.id;
    answer(&app, &office, id, "Yes, on a leash.").await;
    let mut message = ConversationMessage::query()
        .filter(ConversationMessage::kind.eq(MessageKind::Answer))
        .first_or_fail()
        .await?;
    let retry = format!("/answers/{}/retry", message.id);

    app.post(&retry)
        .acting_as(&office.maria)
        .await
        .assert_invalid(&["status"]);
    update!(message {
        email_status: GuestEmailStatus::Failed
    })
    .await?;
    app.post(&retry).acting_as(&office.maria).await.assert_valid(&[]);
    office.work(&app).await;
    office.mail.assert_sent_times::<ConversationMail>(1);

    Ok(())
}

#[laravel::test]
async fn a_conversation_needs_its_link_or_a_code(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    ask(&app).await;
    let conversation = the_conversation().await?;

    // A browser that sent nothing sees nothing, and changes nothing...
    app.get("/conversation")
        .await
        .assert_inertia()
        .component("public/FindConversation");
    app.put("/conversation").json(json!({ "text": "Let me in." })).await;
    assert_eq!(ConversationMessage::query().count().await?, 1);

    // The link opens it, and then works no longer from the address bar...
    let opened = app.get(&office.links()[0]).await;
    opened.assert_redirect_to("/conversation");
    app.get("/conversation")
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .equals("reference", conversation.reference.as_str());
    app.get(format!(
        "http://red-carabao.tourkada.test/conversations/{}",
        conversation.id
    ))
    .await
    .assert_forbidden();

    // So does a code, which goes only to the address of the conversation...
    let guess = json!({ "reference": conversation.reference, "email": "someone@example.com" });
    let wrong = app.post("/conversation/code").json(guess).await;
    wrong.assert_redirect_to("/conversation");
    assert!(office.mail.queued::<OneTimeCode>().is_empty());

    let theirs = json!({ "reference": conversation.reference.to_lowercase(), "email": "Maya@Example.com" });
    let right = app.post("/conversation/code").json(theirs).await;
    right.assert_redirect_to("/conversation");
    let code = office.mail.queued::<OneTimeCode>()[0].mailable().code.clone();
    let code = json!({ "code": code });

    for stranger in [&wrong, &opened] {
        app.put("/conversation/code")
            .with_cookies_from(stranger)
            .json(code.clone())
            .await
            .assert_invalid(&["code"]);
    }

    app.put("/conversation/code")
        .with_cookies_from(&right)
        .json(json!({ "code": "wrong1" }))
        .await
        .assert_invalid(&["code"]);
    let opened = app.put("/conversation/code").with_cookies_from(&right).json(code).await;
    opened.assert_redirect_to("/conversation");
    app.get("/conversation")
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .component("public/Conversation");

    // Everything closes again after a while, and when the customer says so...
    let closed = app.delete("/conversation").with_cookies_from(&opened).await;
    app.get("/conversation")
        .with_cookies_from(&closed)
        .await
        .assert_inertia()
        .component("public/FindConversation");

    Ok(())
}

#[laravel::test]
async fn a_customer_reopens_a_resolved_conversation_by_writing(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    let asked = ask(&app).await;
    let id = the_conversation().await?.id;
    answer(&app, &office, id, "Yes, on a leash.").await;
    let resolution = format!("/messages/{id}/resolution");

    app.post(&resolution).acting_as(&office.maria).await.assert_valid(&[]);
    assert_eq!(the_conversation().await?.status, ConversationStatus::Resolved);
    // Staff reopen it before they answer, so nothing is sent from a conversation that looks finished...
    app.post(format!("/messages/{id}/answers"))
        .acting_as(&office.maria)
        .json(json!({ "text": "One more thing." }))
        .await
        .assert_invalid(&["status"]);
    app.delete(&resolution).acting_as(&office.maria).await.assert_valid(&[]);
    assert_eq!(the_conversation().await?.status, ConversationStatus::Open);
    app.post(&resolution).acting_as(&office.maria).await.assert_valid(&[]);

    app.put("/conversation")
        .with_cookies_from(&asked)
        .json(json!({ "text": "And a cat?" }))
        .await
        .assert_redirect_to("/conversation");
    let conversation = the_conversation().await?;
    assert_eq!(conversation.status, ConversationStatus::Open);
    assert!(conversation.is_waiting);
    // The person who looks after it hears about it...
    office.work(&app).await;
    assert_eq!(office.alerts(), ["maria@red-carabao.test"]);

    Ok(())
}

#[laravel::test]
async fn staff_choose_who_looks_after_a_conversation(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    ask(&app).await;
    let id = the_conversation().await?.id;
    let marco = create!(User::factory() { name: "Marco Manager" }).await?;
    let guide = User::factory().field_staff().create().await?;
    let assignment = format!("/messages/{id}/assignment");
    let list = async |person: &User| app.get("/messages?show=mine").acting_as(person).await;

    list(&marco).await.assert_inertia().has_count("conversations.data", 0);
    app.put(&assignment)
        .acting_as(&office.maria)
        .json(json!({ "user_id": marco.id }))
        .await
        .assert_valid(&[]);
    list(&marco).await.assert_inertia().has_count("conversations.data", 1);
    list(&office.maria)
        .await
        .assert_inertia()
        .has_count("conversations.data", 0);

    // A guide can't open messages, so can't look after one...
    app.put(&assignment)
        .acting_as(&office.maria)
        .json(json!({ "user_id": guide.id }))
        .await
        .assert_invalid(&["user_id"]);
    app.put(&assignment)
        .acting_as(&office.maria)
        .json(json!({ "user_id": null }))
        .await
        .assert_valid(&[]);
    assert_eq!(the_conversation().await?.assigned_to, None);

    Ok(())
}

#[laravel::test]
async fn the_site_offers_a_chat_only_while_someone_is_here(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    let is_answering = async |expected: bool| {
        app.get("/contact")
            .await
            .assert_inertia()
            .equals("site.is_answering", expected);
    };

    is_answering(false).await;
    app.get("/messages").acting_as(&office.maria).await.assert_ok();
    is_answering(true).await;

    // Whoever is here gets a few minutes to answer before we email anyone...
    ask(&app).await;
    office
        .queue
        .assert_pushed_where::<AlertOffice>(|job| job.delay() == 5.minutes());

    // With nobody here the office hears at once, and still hears about the one that nobody answered...
    app.travel(1.minute());
    is_answering(false).await;
    ask(&app).await;
    office
        .queue
        .assert_pushed_where::<AlertOffice>(|job| job.delay() == 0.minutes());
    office.work(&app).await;
    assert_eq!(office.alerts().len(), 2);

    Ok(())
}

#[laravel::test]
async fn the_office_sees_who_waits(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    ask(&app).await;
    let waiting = async |expected: u64| {
        app.get("/messages")
            .acting_as(&office.maria)
            .await
            .assert_inertia()
            .equals("auth.messages_waiting", expected);
    };

    waiting(1).await;
    answer(&app, &office, the_conversation().await?.id, "Yes, on a leash.").await;
    waiting(0).await;

    for (search, found) in [("maya santos", 1), ("DOG", 1), ("cat", 0)] {
        app.get(format!("/messages?search={}", search.replace(' ', "+")))
            .acting_as(&office.maria)
            .await
            .assert_inertia()
            .has_count("conversations.data", found);
    }

    Ok(())
}

#[laravel::test]
async fn the_office_knows_whether_a_booking_is_theirs(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    let booking = create!(Booking::factory() { reference: "ABCD2345" }).await?;
    let mut lead = create!(Guest::factory().lead() { booking: &booking, email: "other@example.com" }).await?;
    let mut form = question();
    form["booking_reference"] = json!("abcd-2345");
    app.post("/contact").json(form).await.assert_valid(&[]);
    let address = format!("/messages/{}", the_conversation().await?.id);
    let is_theirs = async |expected: bool| {
        app.get(&address)
            .acting_as(&office.maria)
            .await
            .assert_inertia()
            .equals("booking.id", booking.id)
            .equals("booking.is_theirs", expected);
    };

    is_theirs(false).await;
    update!(lead {
        email: "maya@example.com"
    })
    .await?;
    is_theirs(true).await;

    Ok(())
}

#[laravel::test]
async fn nobody_floods_the_office_or_a_strangers_inbox(app: Application) -> laravel::Result<()> {
    let _office = office().await?;
    let mut form = question();
    form["website"] = json!("https://spam.example");
    app.post("/contact").json(form).await.assert_invalid(&["text"]);
    assert_eq!(Conversation::query().count().await?, 0);

    // Five from one connection, and five to one address from any...
    for place in [[10, 0, 0, 1], [10, 0, 0, 2]] {
        for turn in 1..=6 {
            let mut form = question();
            form["email"] = json!(format!("{}-{turn}@example.com", place[3]));
            let sent = app.post("/contact").with_ip(place).json(form).await;

            if turn <= 5 {
                sent.assert_valid(&[]);
            } else {
                sent.assert_invalid(&["text"]);
            }
        }
    }

    for turn in 1..=6 {
        let sent = app.post("/contact").with_ip([10, 0, 1, turn]).json(question()).await;

        if turn <= 5 {
            sent.assert_valid(&[]);
        } else {
            sent.assert_invalid(&["text"]);
        }
    }

    Ok(())
}

#[laravel::test]
async fn a_question_reaches_only_its_own_company(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    let other = isla_verde("owner@isla-verde.test").await?;
    ask(&app).await;

    let page = app.get("/messages").acting_as(&office.maria).await;
    page.assert_inertia().has_count("conversations.data", 1);
    assert!(!page.text().contains("Isla Verde"));
    tenancy::within(Tenant::Company(other.company.id), async || {
        assert_eq!(conversations::waiting().await?, 1);
        assert!(
            !conversations::office_is_here().await?,
            "only Red Carabao has Messages open"
        );

        Ok(())
    })
    .await?;
    tenancy::within(Tenant::Company(office.company_id), async || {
        assert!(conversations::office_is_here().await?);

        Ok(())
    })
    .await?;

    // Neither its reference nor a code from here opens the other company's conversation...
    let theirs = json!({ "reference": "VERDE234", "email": other.conversation.email });
    app.post("/conversation/code").json(theirs).await;
    assert!(office.mail.queued::<OneTimeCode>().is_empty());

    Ok(())
}

#[laravel::test]
async fn a_link_for_another_company_opens_nothing(app: Application) -> laravel::Result<()> {
    let office = office().await?;
    isla_verde("owner@isla-verde.test").await?;
    ask(&app).await;
    let link = office.links()[0].replace("red-carabao", "isla-verde");

    app.get(&link).await.assert_forbidden();

    // The link stops working two weeks later...
    app.travel(15.days());
    app.get(&office.links()[0]).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn whoever_waits_longest_comes_first(app: Application) -> laravel::Result<()> {
    let office = office().await?;

    for (subject, is_waiting, minutes) in [
        ("Answered", false, 1),
        ("Waits a while", true, 5),
        ("Waits longest", true, 60),
        ("Answered long ago", false, 90),
    ] {
        create!(Conversation::factory() {
            subject: subject,
            is_waiting: is_waiting,
            last_message_at: laravel::now() - minutes.minutes(),
        })
        .await?;
    }

    app.get("/messages")
        .acting_as(&office.maria)
        .await
        .assert_inertia()
        .equals("conversations.data.0.subject", "Waits longest")
        .equals("conversations.data.1.subject", "Waits a while")
        .equals("conversations.data.2.subject", "Answered")
        .equals("conversations.data.3.subject", "Answered long ago");

    Ok(())
}
