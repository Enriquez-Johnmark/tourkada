use laravel::Application;
use laravel::db;
use laravel::foundation::ApplicationBuilder;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

use crate::actions::two_step;
use crate::models::{
    AffiliateCode, BlackoutDate, BoatClosure, BoatPhoto, BoatTrip, Booking, CancellationRequest, Company, Conversation,
    ConversationMessage, DateChange, DateChangeAnswer, DateWish, Departure, DepartureSchedule, DepartureStatus,
    DiscountRequest, EmailAccount, GiftVoucher, Guest, GuestEmail, Invoice, MoveRequest, OnlinePayment,
    OnlinePaymentStatus, OnlineRefund, PackagePhoto, Payment, PaymentDispute, PaymentWay, PlaceText, Post, Question,
    Review, Ride, Room, TourPackage, TripReport, User, Vehicle, WaitingListEntry, Waiver,
};
use crate::models::{Newsletter, Subscriber};
use crate::tenancy::{self, Tenant};

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

/// The company most tests work in. Records created directly in the test belong to it.
pub async fn red_carabao() -> laravel::Result<Company> {
    let company = create!(Company::factory() { name: "Red Carabao", slug: "red-carabao" }).await?;
    tenancy::assume(&company).await?;

    Ok(company)
}

/// Give a company its tax details, and turn on what they allow.
pub async fn with_tax_details(company: &mut Company) -> laravel::Result<()> {
    update!(company {
        tax_name: "Red Carabao Travel and Tours",
        tax_number: "123-456-789-00000",
        tax_address: "12 Rizal Street, Tagbilaran City",
        is_vat_registered: true,
        gives_receipts: true,
        invoices_since: date(2026, 12, 1),
    })
    .await
}

/// A second company, whose records Red Carabao must never see. "Isla Verde" is in every name it has.
pub struct Neighbour {
    pub company: Company,
    pub admin: User,
    pub agent: User,
    pub package: TourPackage,
    pub photo: PackagePhoto,
    pub post: Post,
    pub place: PlaceText,
    pub departure: Departure,
    pub schedule: DepartureSchedule,
    pub blackout: BlackoutDate,
    pub vehicle: Vehicle,
    pub boat_photo: BoatPhoto,
    pub boat_closure: BoatClosure,
    pub ride: Ride,
    pub report: TripReport,
    pub newsletter: Newsletter,
    pub waiver: Waiver,
    pub room: Room,
    pub booking: Booking,
    pub guest: Guest,
    pub code: AffiliateCode,
    pub discount_request: DiscountRequest,
    pub cancellation_request: CancellationRequest,
    pub move_request: MoveRequest,
    pub email: GuestEmail,
    pub conversation: Conversation,
    pub answer: ConversationMessage,
    pub date_change_answer: DateChangeAnswer,
    pub review: Review,
    pub waiting: WaitingListEntry,
    pub payment: Payment,
    pub payment_way: PaymentWay,
    pub gift_voucher: GiftVoucher,
    pub invoice: Invoice,
    pub online_payment: OnlinePayment,
    pub payment_dispute: PaymentDispute,
}

/// Create the second company. Give its Admin the email address of someone at Red Carabao to test shared addresses.
pub async fn isla_verde(email: &str) -> laravel::Result<Neighbour> {
    let company = create!(Company::factory() {
        name: "Isla Verde",
        slug: "isla-verde",
        about: "The Isla Verde Family",
        tax_name: "Isla Verde Dive Shop",
        tax_number: "222-333-444-00000",
        tax_address: "Isla Verde",
        is_vat_registered: false,
        gives_receipts: true,
        invoices_since: date(2020, 1, 1),
        impact: "Isla Verde plants mangroves",
        questions: vec![Question {
            question: "Where is Isla Verde?".to_owned(),
            answer: "South of Luzon".to_owned(),
        }],
    })
    .await?;

    tenancy::within(Tenant::Company(company.id), async || {
        let admin = create!(User::factory().admin() {
            name: "Isla Verde Admin",
            email: email,
            password: "another-password",
        })
        .await?;
        let agent = create!(User::factory().agent() { name: "Isla Verde Agent" }).await?;
        let package = create!(TourPackage::factory() { title: "Isla Verde Dive", slug: "same-address" }).await?;
        let photo = create!(PackagePhoto::factory() { tour_package: &package }).await?;
        let departure = Departure::factory()
            .status(DepartureStatus::Scheduled)
            .for_(Departure::tour_package, &package)
            .create()
            .await?;
        departure.staff().attach(&admin).await?;
        let schedule = DepartureSchedule::factory()
            .for_(DepartureSchedule::tour_package, &package)
            .create()
            .await?;
        let post =
            create!(Post::factory().published() { title: "Isla Verde Stories", slug: "isla-verde-stories" }).await?;
        let place = create!(PlaceText::factory() { slug: "isla-verde-reef", name: "Isla Verde Reef" }).await?;
        let blackout = create!(BlackoutDate::factory() { reason: "Isla Verde Fiesta" }).await?;
        let vehicle = create!(Vehicle::factory() { name: "Isla Verde Boat" }).await?;
        departure.vehicles().attach(&vehicle).await?;
        create!(BoatTrip::factory() { vehicle: &vehicle, tour_package: &package }).await?;
        let boat_photo =
            create!(BoatPhoto::factory() { vehicle: &vehicle, description: "Isla Verde from the boat" }).await?;
        let boat_closure = create!(BoatClosure::factory() { vehicle: &vehicle, reason: "Isla Verde Repairs" }).await?;
        let drive = create!(TourPackage::factory().ride() { title: "Isla Verde Transfer" }).await?;
        let ride = create!(Ride::factory() { tour_package: &drive, starts_from: "Isla Verde Pier" }).await?;
        ride.vehicles().attach(&vehicle).await?;
        let room = create!(Room::factory() { departure: &departure, name: "Isla Verde Suite" }).await?;

        let booking = create!(Booking::factory() {
            departure: &departure,
            emergency_contact_name: "Isla Verde Relative",
            agent_id: agent.id,
        })
        .await?;
        let guest = create!(Guest::factory().lead().confirmed() {
            booking: &booking,
            last_name: "Isla Verde Guest",
            room_id: room.id,
        })
        .await?;

        let report = create!(TripReport::factory() {
            departure: &departure,
            body: "Isla Verde Incident",
            author_name: "Isla Verde Guide",
        })
        .await?;

        db::query!("INSERT INTO visits (tour_package_id, day, opened) VALUES ({package.id}, '2027-01-01', 1)")
            .insert()
            .await?;

        create!(Subscriber::factory() { email: "reader@isla-verde.test" }).await?;
        let newsletter = create!(Newsletter::factory() { subject: "Isla Verde News" }).await?;

        let waiver = create!(Waiver::factory() {
            booking: &booking,
            guest: &guest,
            signed_by: "Isla Verde Signature",
        })
        .await?;

        let code = create!(AffiliateCode::factory() { agent: &agent }).await?;
        let discount_request = create!(DiscountRequest::factory() { booking: &booking, agent: &agent }).await?;

        let cancellation_request = create!(CancellationRequest::factory() { booking: &booking }).await?;

        let move_request = create!(MoveRequest::factory() { booking: &booking, departure: &departure }).await?;
        let email = create!(GuestEmail::factory().failed() { booking: &booking, subject: "Isla Verde News" }).await?;
        let conversation = create!(Conversation::factory() {
            reference: "VERDE234",
            name: "Isla Verde Customer",
            subject: "Isla Verde Question",
            booking_reference: booking.reference.as_str(),
        })
        .await?;
        let answer = create!(ConversationMessage::factory() {
            conversation: &conversation,
            body: "Isla Verde Answer",
        })
        .await?;
        let date_change_answer = create!(DateChangeAnswer::factory() {
            booking: &booking,
            date_change: DateChange::factory().for_(DateChange::departure, &departure).cancelled_trip(),
        })
        .await?;

        let payment = create!(Payment::factory() { booking: &booking }).await?;
        let payment_way = PaymentWay::factory().create().await?;
        let gift_voucher = create!(GiftVoucher::factory() {
            for_name: "Vera Verde",
            buyer_email: "buyer@isla-verde.test"
        })
        .await?;
        let invoice = create!(Invoice::factory() {
            booking: &booking,
            number: "VERDE-7",
            number_key: "VERDE-7",
            issued_on: departure.departs_on,
        })
        .await?;
        create!(EmailAccount::factory() { address: "trips@isla-verde.test" }).await?;
        let online_payment = OnlinePayment::factory().create().await?;
        let disputed = create!(OnlinePayment::factory() {
            payment_account_id: online_payment.payment_account_id,
            booking: &booking,
            status: OnlinePaymentStatus::Paid,
            payment_number: "pay_verde",
            returned_centavos: 1_000,
        })
        .await?;
        let payment_dispute = create!(PaymentDispute::factory() {
            payment_account_id: online_payment.payment_account_id,
            online_payment: &disputed,
            reason: "Isla Verde is unknown to me",
        })
        .await?;
        create!(OnlineRefund::factory() { booking: &booking, payment: &payment }).await?;
        let waiting = create!(WaitingListEntry::factory() {
            departure: &departure,
            email: "waiting@isla-verde.test",
        })
        .await?;

        create!(DateWish::factory() {
            tour_package: &package,
            email: "wishing@isla-verde.test",
        })
        .await?;

        let review = create!(Review::factory() {
            booking: &booking,
            tour_package: &package,
            author: "Isla Verde Traveller",
            body: "Isla Verde Memories",
        })
        .await?;

        Ok(Neighbour {
            company,
            admin,
            agent,
            package,
            photo,
            post,
            place,
            departure,
            schedule,
            blackout,
            vehicle,
            boat_photo,
            boat_closure,
            ride,
            report,
            newsletter,
            waiver,
            room,
            booking,
            guest,
            code,
            discount_request,
            cancellation_request,
            move_request,
            email,
            conversation,
            answer,
            date_change_answer,
            review,
            waiting,
            payment,
            payment_way,
            gift_voucher,
            invoice,
            online_payment,
            payment_dispute,
        })
    })
    .await
}

pub fn configure() -> ApplicationBuilder {
    configure_with_commits().refresh_database()
}

/// Settings for a test whose requests must run on several connections at once. Nothing is rolled back, so the test
/// needs a database of its own.
pub fn configure_with_commits() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "testing"),
        ("APP_NAME", "Tourkada"),
        // Requests in tests go to this company unless they name another address...
        ("APP_URL", "http://red-carabao.tourkada.test"),
        ("APP_DOMAIN", "tourkada.test"),
        ("APP_DEBUG", "true"),
        ("BCRYPT_ROUNDS", "4"),
        ("BROADCAST_CONNECTION", "discard"),
        ("CACHE_STORE", "memory"),
        ("FEATURE_STORE", "memory"),
        ("INERTIA_SSR", "false"),
        ("MAIL_MAILER", "log"),
        ("OTEL_SDK_DISABLED", "true"),
        ("QUEUE_CONNECTION", "sync"),
        ("SEARCH_ENGINE", "database"),
        ("SESSION_DRIVER", "memory"),
        ("SMS_SENDER", "log"),
        ("WORKFLOW_STORE", "memory"),
    ])
}

/// Sign in through the form, with a code when the person needs one. Use this and not `acting_as` when a test is about
/// the session itself.
pub async fn sign_in(app: &Application, user: &User) -> laravel::Result<TestResponse> {
    let signed_in = app
        .post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "true"),
        ])
        .await;
    let Some(secret) = &user.two_step_secret else {
        return Ok(signed_in);
    };
    let code = two_step::code_at(secret, two_step::step_at(laravel::now().timestamp()))?;

    Ok(app
        .post("/two-step")
        .with_cookies_from(&signed_in)
        .form([("code", code)])
        .await)
}
