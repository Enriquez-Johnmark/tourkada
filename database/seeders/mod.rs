use laravel::db::seeder;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::date;

use crate::models::{
    ActivityLevel, AffiliateCode, BirthDate, BoatClosure, BoatTrip, Booking, BookingSource, Company, Conversation,
    ConversationMessage, Departure, DepartureSchedule, DepartureStatus, Discount, DiscountKind, Extra, ExtraPer,
    ExtraRate, FeePaid, GiftVoucher, GiftVoucherStatus, Guest, GuestEmail, GuestEmailKind, Invoice, ItineraryDay,
    LocalFee, Meal, MessageKind, OnlinePayment, OnlinePaymentStatus, Payment, PaymentAccount, PaymentDispute,
    PaymentWay, PickupPlace, PlaceText, Post, Provider, Question, Review, Ride, Role, Stop, Subscriber, TourPackage,
    TripReach, TripRequest, User, Vehicle, WaitingListEntry,
};
use crate::philippine_time;
use crate::tenancy::{self, Tenant};

/// Sample data for local development only. Every account's password is "password".
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    laravel::abort_if(laravel::config().app.env.is_production(), 403)?;

    let (red_carabao, isla_verde) = tenancy::within(Tenant::Platform, async || {
        create!(User::factory().platform_admin().without_two_step() { name: "Olive Owner", email: "owner@example.com" }).await?;

        Ok((
            create!(Company::factory() {
                name: "Red Carabao",
                slug: "red-carabao",
                brand_color: "#9b2c1f",
                trip_reach: TripReach::OneCountry,
                contact_email: "hello@red-carabao.example",
                contact_phone: "+63 917 555 0100",
                address: "12 Rizal Street\nTagbilaran City, Bohol",
                booking_terms: "Bring a valid ID or passport.\nChildren under 12 need an adult with them.",
                cancellation_policy: "Write or call us as early as you can. The fees below depend on the day we hear \
                    from you.",
                waiver: "Boats, water and narrow roads have risks, also with a good crew and fine weather.\n\n\
                    I am fit enough for this trip. I will tell the guide about any illness, injury or medicine that \
                    matters. I will do what the crew asks.",
                takes_online_bookings: true,
                asks_for_reviews: true,
                takes_private_trips: true,
                rents_boats: true,
                rents_vans: true,
                sells_gift_vouchers: true,
                tax_name: "Red Carabao Travel and Tours",
                tax_number: "123-456-789-00000",
                tax_address: "12 Rizal Street, Tagbilaran City, Bohol",
                is_vat_registered: false,
                gives_receipts: true,
                invoices_since: philippine_time::today()? - 30.days(),
                sends_news: true,
                about: "We are a small team from Tagbilaran, and most of our guides grew up in the towns we visit.\n\n\
                    ## How we travel\n\n\
                    - Small groups, so everyone hears the guide\n\
                    - Lunch with families we have known for years\n\
                    - No rushing between photo stops\n\n\
                    Come and see Bohol the way we would show it to a friend.",
                impact: "Every guide and driver we work with lives on the island, and we pay them above the usual day \
                    rate.\n\n\
                    ## On the water\n\n\
                    We bring refill stations instead of plastic bottles, and nobody stands on the coral.\n\n\
                    ## In the villages\n\n\
                    Lunch is cooked by families along the way. What they earn stays with them.",
                questions: [
                    (
                        "Do you pick us up at our hotel?",
                        "Yes, anywhere in Tagbilaran and on Panglao. Write your hotel in your booking, and we send you \
                         the time the evening before.",
                    ),
                    (
                        "Can we bring small children?",
                        "Yes. Tell us their ages when you book, so we bring the right **car seats** and life vests.",
                    ),
                    (
                        "What happens when it rains?",
                        "Most trips run in light rain. If a trip can't run, we offer another date or cancel it without \
                         a fee.",
                    ),
                ]
                .map(|(question, answer)| Question {
                    question: question.to_owned(),
                    answer: answer.to_owned(),
                })
                .to_vec(),
            })
            .await?,
            create!(Company::factory() { name: "Isla Verde Tours", slug: "isla-verde" }).await?,
        ))
    })
    .await?;

    tenancy::within(Tenant::Company(red_carabao.id), async || {
        for (name, email, role) in [
            ("Ana Admin", "admin@example.com", Role::Admin),
            ("Marco Manager", "manager@example.com", Role::Manager),
            ("Fe Fieldstaff", "field@example.com", Role::FieldStaff),
            ("Pilar Agent", "agent@example.com", Role::Agent),
        ] {
            create!(User::factory() { name: name, email: email, role: role }).await?;
        }

        let guide = User::query()
            .filter(User::role.eq(Role::FieldStaff))
            .first_or_fail()
            .await?;
        let tour = create!(TourPackage::factory().published() {
            title: "Bohol Countryside Day Tour",
            slug: "bohol-countryside-day-tour",
            needs_waiver: true,
            place: "Bohol",
            kinds: vec!["For families".to_owned(), "Culture".into()],
            pickup_places: vec![
                PickupPlace { name: "Alona Beach, by the dive shops".into(), minutes_before: 75 },
                PickupPlace { name: "Tagbilaran City Hall".into(), minutes_before: 30 },
            ],
            summary: "The Chocolate Hills, a river lunch in Loboc and the oldest churches of Bohol, in one easy day.",
            activity_level: ActivityLevel::Easy,
            highlights: [
                "The view over the Chocolate Hills",
                "Lunch on a boat on the Loboc River",
                "Tarsiers, awake or asleep, from a quiet distance",
                "Churches that have stood for centuries",
            ]
            .map(str::to_owned)
            .to_vec(),
            good_for: vec![
                "Families, also with small children".to_owned(),
                "People who like to see a lot in one day".into(),
            ],
            not_for: vec!["People who get sick on winding roads".to_owned()],
            after_trip_message: "We meet at 7 tonight at the grill by the plaza, for whoever still has energy. Come as \
                you are.",
        })
        .await?;
        let island = create!(TourPackage::factory().published() {
            title: "Panglao Island Hopping",
            slug: "panglao-island-hopping",
            needs_waiver: true,
            place: "Panglao",
            kinds: vec!["For families".to_owned(), "Snorkeling".into()],
            summary: "Dolphins at sunrise, snorkeling at Balicasag, and lunch on Virgin Island.",
            activity_level: ActivityLevel::Light,
            highlights: vec![
                "Dolphins from the boat, on most mornings".to_owned(),
                "The reef wall at Balicasag".into(),
                "Lunch on a sandbar".into(),
            ],
            itinerary: vec![ItineraryDay {
                title: "Out to the islands".into(),
                description: Some("We leave the beach at 6, when the dolphins are out, and are back by 2.".into()),
                stops: stops([
                    ("Alona Beach", 9.548, 123.7716),
                    ("Balicasag Island", 9.517, 123.6844),
                    ("Virgin Island", 9.5617, 123.719),
                    ("Alona Beach", 9.548, 123.7716),
                ]),
                meals: vec![Meal::Lunch],
                ..ItineraryDay::default()
            }],
            inclusions: vec!["Boat and crew".to_owned(), "Snorkel and mask".into(), "Lunch".into()],
            exclusions: vec!["Towels".to_owned()],
            meeting_point: "Alona Beach, by the dive shops",
            departure_time: "06:00",
            base_price_centavos: 180_000,
            extra_rates: vec![ExtraRate { name: "Child".into(), price_centavos: 120_000 }],
            local_fees: vec![
                LocalFee { name: "Environmental fee".into(), price_centavos: 10_000, paid: FeePaid::InPrice },
                LocalFee { name: "Terminal fee".into(), price_centavos: 2_000, paid: FeePaid::OnTheDay },
            ],
            extras: vec![
                Extra { name: "Kayak for an hour".into(), price_centavos: 50_000, per: ExtraPer::Guest },
                Extra { name: "Underwater photos".into(), price_centavos: 150_000, per: ExtraPer::Booking },
            ],
        })
        .await?;

        let weekend = create!(TourPackage::factory().published() {
            title: "Siquijor Long Weekend",
            slug: "siquijor-long-weekend",
            place: "Siquijor",
            kinds: vec!["For couples".to_owned(), "Beach".into()],
            summary: "Three slow days of waterfalls, old trees and coral, with two nights by the beach.",
            activity_level: ActivityLevel::Moderate,
            highlights: vec![
                "A swim under Cambugahay Falls".to_owned(),
                "The reef at Tulapos, with a guide from the village".into(),
                "Two nights by the beach".into(),
            ],
            good_for: vec![
                "People who like quiet places and slow mornings".to_owned(),
                "Swimmers, also beginners".into(),
                "Children of 7 and older".into(),
            ],
            not_for: vec![
                "People who can't take the steep steps to the falls".to_owned(),
                "Anyone who needs a strong phone signal every day".into(),
            ],
            itinerary: [
                (
                    "Around the island",
                    "The ferry leaves at 8. We go around the coast and swim at Cambugahay Falls.",
                    stops([
                        ("Tagbilaran Pier", 9.6496, 123.8515),
                        ("Larena", 9.2486, 123.591),
                        ("Cambugahay Falls", 9.1353, 123.6277),
                    ]),
                    vec![Meal::Lunch],
                    Some("Beach inn in San Juan".to_owned()),
                ),
                (
                    "On the reef",
                    "Snorkeling at Tulapos with a guide from the village, then a free afternoon.",
                    stops([("Tulapos", 9.2745, 123.6416), ("San Juan", 9.1586, 123.4948)]),
                    vec![Meal::Breakfast, Meal::Lunch],
                    Some("Beach inn in San Juan".to_owned()),
                ),
                (
                    "Home again",
                    "Breakfast by the sea, the old convent of Lazi, and the ferry at 2.",
                    stops([("Lazi", 9.1283, 123.6336), ("Tagbilaran Pier", 9.6496, 123.8515)]),
                    vec![Meal::Breakfast],
                    None,
                ),
            ]
            .map(|(title, description, stops, meals, stay)| ItineraryDay {
                title: title.to_owned(),
                description: Some(description.to_owned()),
                stops,
                meals,
                stay,
            })
            .to_vec(),
            inclusions: vec!["Ferry".to_owned(), "Two nights in a twin room".into(), "Breakfast".into()],
            meeting_point: "Tagbilaran Pier",
            base_price_centavos: 890_000,
            booking_opens_days: 60,
        })
        .await?;
        create!(TourPackage::factory().published() {
            title: "Batanes in Six Days",
            slug: "batanes-in-six-days",
            place: "Batanes",
            kinds: vec!["For couples".to_owned()],
            summary: "Stone houses, green hills and the wildest coast in the country, at a walking pace.",
            activity_level: ActivityLevel::Moderate,
            itinerary: [
                ("To Basco", "A morning flight, then the lighthouse at sunset."),
                ("Batan by jeepney", "The hills of Vayang, the boulder beach and coffee at the honesty shop."),
                ("Over to Sabtang", "A wooden boat to the stone houses of Savidug and Chavayan."),
                ("A walk in the hills", "Five hours over grass and along cliffs, with lunch on the way."),
                ("A day of your own", "Sleep, swim or cycle. We know who rents good bikes."),
                ("Home again", "Breakfast, the market and a flight before noon."),
            ]
            .map(|(title, description)| ItineraryDay {
                title: title.to_owned(),
                description: Some(description.to_owned()),
                ..ItineraryDay::default()
            })
            .to_vec(),
            inclusions: vec!["Five nights in a guesthouse".to_owned(), "Breakfast and dinner".into(), "Boats".into()],
            exclusions: vec!["Flights".to_owned()],
            meeting_point: "Basco Airport",
            base_price_centavos: 2_450_000,
            expected_when: "next April",
        })
        .await?;

        let today = philippine_time::today()?;
        let agent = User::query().filter(User::role.eq(Role::Agent)).first_or_fail().await?;
        create!(AffiliateCode::factory() { agent: &agent, code: "PILAR" }).await?;
        create!(AffiliateCode {
            code: "WELCOME10",
            discount: (Discount {
                kind: DiscountKind::Percent,
                amount: 10
            }),
            max_bookings: 50,
        })
        .await?;
        create!(PlaceText::factory() {
            slug: "bohol",
            name: "Bohol",
            body: "Bohol is the island we call home. Most people come for the Chocolate Hills and the tarsiers, and both \
                are worth the early start.\n\n\
                Stay a little longer if you can. The **Loboc River** is at its best after the lunch boats have gone, and \
                the villages in the hills are cooler than the coast.",
        })
        .await?;
        create!(Post::factory().published() {
            title: "What to bring when you go island hopping",
            slug: "what-to-bring-island-hopping",
            summary: "Six things that make a day on the water better, and two to leave at the hotel.",
            category: "Travel tips",
            tags: vec!["bohol".to_owned(), "packing".to_owned()],
            body: "The boat leaves early and there are no shops on a sandbar. Pack the night before.\n\n\
                ## In your bag\n\n\
                - Water, at least a liter for each of you\n\
                - A dry bag for phones and money\n\
                - Sunscreen that is **safe for reefs**\n\
                - Shoes that can get wet\n\n\
                ## Leave behind\n\n\
                Drones need a permit, and glass isn't allowed on the boat.\n\n\
                Ready to go? [See the trips with seats left](/).",
        })
        .await?;
        let conversation = create!(Conversation::factory() {
            name: "Hannah Weiss",
            email: "hannah@example.com",
            subject: "Is the island hopping safe for a five-year-old?",
        })
        .await?;
        create!(ConversationMessage {
            conversation_id: conversation.id,
            kind: MessageKind::Customer,
            body: "We are four, and our youngest can't swim yet. Do you have life vests in her size?",
        })
        .await?;
        let wish = TripRequest {
            tour_package_id: Some(island.id),
            day: Some(today + 50.days()),
            guests: 14,
        };
        let conversation = create!(Conversation::factory() {
            name: "Joel Reyes",
            email: "joel@example.com",
            subject: "Private trip for 14 guests: Panglao Island Hopping",
            trip_request: wish,
        })
        .await?;
        create!(ConversationMessage {
            conversation_id: conversation.id,
            kind: MessageKind::Customer,
            body: "Our whole family comes home for a reunion. Can we have the boat to ourselves?",
        })
        .await?;
        // Nobody has booked this one yet, so the guests of another trip can move to it...
        create!(Departure::factory().status(DepartureStatus::Scheduled) {
            tour_package: &tour,
            departs_on: today + 26.days(),
            decision_on: today + 19.days(),
        })
        .await?;

        // The second date is in a busy week, so it costs more...
        for (days, own_price_centavos) in [(28, None), (35, Some(225_000))] {
            create!(Departure::factory().status(DepartureStatus::Scheduled) {
                tour_package: &island,
                departs_on: today + days.days(),
                decision_on: today + (days - 7).days(),
                departure_time: "06:00",
                own_price_centavos: own_price_centavos,
            })
            .await?;
        }

        // The guide's trip of today...
        let now = create!(Departure::factory().status(DepartureStatus::Confirmed) {
            tour_package: &island,
            departs_on: today,
            decision_on: today - 7.days(),
        })
        .await?;
        now.staff().attach(&guide).await?;
        let friends = create!(Booking::factory() {
            departure: &now,
            source: BookingSource::Phone,
            emergency_contact_name: "Lola Cruz",
            emergency_contact_number: "+63 917 555 0177",
        })
        .await?;
        create!(Guest::factory().lead().confirmed() {
            booking: &friends,
            first_name: "Elena",
            last_name: "Cruz",
            nationality: "PH",
            email: "elena@example.com",
        })
        .await?;
        create!(Guest::factory().confirmed() {
            booking: &friends,
            first_name: "Paolo",
            last_name: "Cruz",
            nationality: "PH",
        })
        .await?;
        create!(Payment::factory().accepted() {
            booking: &friends,
            amount_centavos: 500_000,
            paid_on: today - 7.days(),
        })
        .await?;

        // These two paid a part, and bring the rest in cash...
        for (first_name, last_name) in [("Marco", "Dizon"), ("Lea", "Ramos")] {
            let booking = create!(Booking::factory() {
                departure: &now,
                source: BookingSource::Phone,
                emergency_contact_name: format!("Ana {last_name}"),
                emergency_contact_number: "+63 917 555 0133",
            })
            .await?;
            create!(Guest::factory().lead().confirmed() {
                booking: &booking,
                first_name: first_name,
                last_name: last_name,
                nationality: "PH",
                email: format!("{}@example.com", first_name.to_lowercase()),
            })
            .await?;
            create!(Payment::factory().accepted() {
                booking: &booking,
                paid_on: today - 7.days(),
            })
            .await?;
        }

        // Booking opens 60 days before it...
        create!(Departure::factory().status(DepartureStatus::Scheduled) {
            tour_package: &weekend,
            departs_on: today + 75.days(),
            decision_on: today + 68.days(),
        })
        .await?;
        let away = create!(Departure::factory().status(DepartureStatus::Confirmed) {
            tour_package: &weekend,
            departs_on: today + 47.days(),
            decision_on: today + 40.days(),
            group_chat_url: "https://chat.example.com/siquijor-long-weekend",
        })
        .await?;
        let couple = create!(Booking::factory() { departure: &away, source: BookingSource::Email }).await?;
        create!(Guest::factory().lead().confirmed() {
            booking: &couple,
            first_name: "Sofia",
            last_name: "Marin",
            nationality: "ES",
            email: "sofia@example.com",
        })
        .await?;
        create!(Guest::factory().confirmed() {
            booking: &couple,
            first_name: "Pablo",
            last_name: "Marin",
            nationality: "ES",
        })
        .await?;

        let full = create!(Departure::factory().status(DepartureStatus::Scheduled) {
            tour_package: &island,
            departs_on: today + 42.days(),
            decision_on: today + 35.days(),
            departure_time: "06:00",
            capacity: 2,
            min_pax: 2,
        })
        .await?;
        let pair = create!(Booking::factory() { departure: &full, source: BookingSource::WalkIn }).await?;
        create!(Guest::factory().lead().confirmed() { booking: &pair, first_name: "Paolo", last_name: "Reyes" })
            .await?;
        create!(Guest::factory().confirmed() { booking: &pair, first_name: "Lea", last_name: "Reyes" }).await?;
        create!(WaitingListEntry::factory() { departure: &full, email: "waiting@example.com" }).await?;
        Subscriber::factory().count(3).create().await?;

        create!(DepartureSchedule::factory() {
            tour_package: &tour,
            starts_on: today + 30.days(),
            ends_on: today + 60.days(),
        })
        .await?;

        let practice = create!(PaymentAccount::factory() {
            provider: Provider::Practice,
            secret_key: "",
            key_ending: "",
            methods: laravel::db::Json(Vec::new()),
        })
        .await?;

        // Someone gave a part of these back in the provider's own site, and the last one is disputed...
        let mut disputed = None;

        for (booking, amount_centavos, returned_centavos) in [
            (&couple, 200_000, 50_000),
            (&couple, 150_000, 75_000),
            (&pair, 120_000, 30_000),
            (&pair, 180_000, 0),
        ] {
            let number = format!("pretend-{amount_centavos}");
            create!(Payment::factory().accepted() {
                booking: booking,
                payment_account_id: practice.id,
                way: Provider::Practice.way(),
                amount_centavos: amount_centavos,
                paid_on: today - 3.days(),
                reference: number.as_str(),
            })
            .await?;
            let page = create!(OnlinePayment::factory() {
                payment_account: &practice,
                booking: booking,
                amount_centavos: amount_centavos,
                status: OnlinePaymentStatus::Paid,
                payment_number: number,
                seen_centavos: amount_centavos,
                returned_centavos: returned_centavos,
                returned_on: (returned_centavos > 0).then_some(today - 1.day()),
            })
            .await?;
            disputed = Some(page);
        }

        create!(PaymentDispute::factory() {
            payment_account: &practice,
            online_payment: disputed.as_ref().or_abort(500)?,
            amount_centavos: 180_000,
        })
        .await?;
        create!(PaymentWay::factory() { name: "GCash" }).await?;
        create!(PaymentWay::factory() {
            name: "BDO",
            account_number: "0012 3456 7890",
            instructions: "From abroad, use the SWIFT code BNORPHMM.",
        })
        .await?;

        create!(GiftVoucher::factory() {
            amount_centavos: 500_000,
            for_name: "Lola Ines",
            message: "Happy 70th birthday! Go and see the Chocolate Hills.",
            buyer_name: "Ben Reyes",
        })
        .await?;
        create!(GiftVoucher::factory() {
            status: GiftVoucherStatus::Waiting,
            amount_centavos: 250_000,
            for_name: "Carla",
            buyer_name: "Dina Lim",
            buyer_email: "dina@example.com",
            payment_number: "9012 345 678901",
        })
        .await?;

        let van = create!(Vehicle::factory() { name: "White van", seats: 12 }).await?;
        let boat = create!(Vehicle::factory().offered() {
            name: "MB Amihan",
            slug: "mb-amihan",
            seats: 20,
            length: "22 m",
            cabins: 3,
            overnight_guests: 6,
            description: "A wooden boat with a shaded deck, three cabins and a cook. The captain knows every quiet \
                          beach between Panglao and Siquijor.\n\nSnorkels, towels and drinking water are on board.",
        })
        .await?;

        for (package, price_centavos, extra_guest_centavos) in
            [(&island, 1_800_000, 120_000), (&weekend, 9_600_000, 850_000)]
        {
            create!(BoatTrip {
                vehicle: &boat,
                tour_package: package,
                price_centavos: price_centavos,
                included_guests: 4,
                extra_guest_centavos: extra_guest_centavos,
            })
            .await?;
        }

        create!(BoatClosure {
            vehicle: &boat,
            starts_on: today + 40.days(),
            ends_on: today + 43.days(),
            reason: "New paint",
        })
        .await?;

        let private_van = create!(Vehicle::factory() { name: "Silver van", seats: 10 }).await?;

        for (starts_from, goes_to, minutes, price_centavos) in [
            ("Panglao Airport", Some("Anda"), 150, 450_000),
            ("Anda", Some("Panglao Airport"), 150, 450_000),
            ("Tagbilaran", None, 480, 600_000),
        ] {
            let title = Ride::title(starts_from, goes_to, minutes);
            let ride = create!(Ride::factory() {
                tour_package: TourPackage::factory().ride().state(move |package, _| {
                    package
                        .slug(title.to_lowercase().replace(": ", "-").replace(' ', "-"))
                        .title(title.clone())
                        .summary("Cool air, room for bags, and a driver who grew up here.")
                        .inclusions(vec!["Fuel".to_owned(), "Tolls".into()])
                        .exclusions(vec!["Parking".to_owned()])
                        .base_price_centavos(price_centavos)
                }),
                starts_from: starts_from,
                goes_to: goes_to,
                minutes: minutes,
                minutes_before: 30,
                minutes_after: if goes_to.is_some() { minutes + 60 } else { 60 },
                waiting: "The first hour is free, then ₱300 for each hour.",
            })
            .await?;
            ride.vehicles().attach(&private_van).await?;
        }

        for (days, status) in [
            (-7, DepartureStatus::Confirmed),
            (5, DepartureStatus::Confirmed),
            (12, DepartureStatus::Scheduled),
            (19, DepartureStatus::Draft),
        ] {
            let departure = create!(Departure::factory().status(status) {
                tour_package: &tour,
                departs_on: today + days.days(),
                decision_on: today + (days - 7).days(),
            })
            .await?;

            if status == DepartureStatus::Confirmed {
                departure.staff().attach(&guide).await?;
                departure.vehicles().attach(&van).await?;
            }

            if status != DepartureStatus::Draft {
                sample_bookings(&departure).await?;
            }

            if days < 0 {
                sample_reviews(&departure).await?;
                sample_invoices(&departure).await?;
            }

            if status == DepartureStatus::Scheduled {
                let booking = create!(Booking::factory() { departure: &departure, agent: &agent }).await?;
                create!(Guest::factory().lead().confirmed() {
                    booking: &booking,
                    first_name: "Noor",
                    last_name: "Haddad",
                    nationality: "JO",
                    contact_number: "+962 7 9555 0102",
                })
                .await?;
            }
        }

        Ok(())
    })
    .await?;

    // The same address as Red Carabao's Admin, to show that each company has its own accounts...
    tenancy::within(Tenant::Company(isla_verde.id), async || {
        create!(User::factory().admin().without_two_step() { name: "Ana Verde", email: "admin@example.com" }).await?;

        Ok(())
    })
    .await
}

/// One booking of each kind, with guests from here and abroad.
async fn sample_bookings(departure: &Departure) -> laravel::Result<()> {
    let family = create!(Booking::factory() {
        departure: departure,
        source: BookingSource::SocialMedia,
        emergency_contact_name: "Rosa Santos",
        emergency_contact_number: "+63 917 555 0144",
        pickup_place: "Alona Beach, by the dive shops",
        guest_request: "One of us doesn't eat pork. We stay at a hotel near the plaza.",
        office_note: "Asked twice about the seats at the front of the van.",
    })
    .await?;
    create!(Guest::factory().lead().confirmed() {
        booking: &family,
        first_name: "Jose",
        last_name: "Santos",
        birthday: BirthDate(date(1984, 6, 12)),
        nationality: "PH",
        address: "12 Mabini Street, Cebu City",
        email: "jose@example.com",
        whatsapp_number: "+63 917 555 0101",
    })
    .await?;
    create!(Guest::factory().confirmed() {
        booking: &family,
        first_name: "Mika",
        last_name: "Santos",
        birthday: BirthDate(date(2016, 2, 3)),
        nationality: "PH",
    })
    .await?;

    create!(Payment::factory().accepted() {
        booking: &family,
        amount_centavos: 150_000,
        paid_on: philippine_time::today()? - 9.days(),
        reference: "9012 345 678901",
        checked_by: "Marco Manager",
    })
    .await?;

    let visitor = create!(Booking::factory() {
        departure: departure,
        source: BookingSource::Email,
        downpayment_percent: 30,
    })
    .await?;
    create!(Payment::factory() {
        booking: &visitor,
        amount_centavos: 75_000,
        paid_on: philippine_time::today()? - 9.days(),
        reference: "9012 345 678902",
    })
    .await?;
    create!(Guest::factory().lead() {
        booking: &visitor,
        first_name: None::<String>,
        last_name: "Suharto",
        nationality: "ID",
        email: "suharto@example.com",
        contact_number: "+62 812 5550 123",
    })
    .await?;

    let caller = create!(Booking::factory() { departure: departure, source: BookingSource::Phone }).await?;
    create!(Guest::factory().lead().expired() { booking: &caller, first_name: "Emma", last_name: "Müller" }).await?;

    Ok(())
}

/// Guests who came back: some wrote about the trip, and the email that asks two others never arrived.
async fn sample_reviews(departure: &Departure) -> laravel::Result<()> {
    for (name, rating, body, reply) in [
        ("Liam", 4, None, None),
        (
            "Yuki",
            3,
            Some("The hills are worth it, but lunch was late and we had to hurry in Loboc."),
            Some("Thank you for telling us. The kitchen now starts an hour earlier."),
        ),
        (
            "Grace",
            5,
            Some(
                "Our guide knew every village by name and waited while my father took his photos. The river lunch was \
                 the best part.",
            ),
            None,
        ),
        ("Camille", 0, None, None),
        ("Paolo", 0, None, None),
    ] {
        let booking = create!(Booking::factory() { departure: departure, source: BookingSource::Website }).await?;
        let email = format!("{}@example.com", name.to_lowercase());
        create!(Guest::factory().lead().confirmed() {
            booking: &booking,
            first_name: name,
            last_name: "Sample",
            email: email.as_str(),
        })
        .await?;

        if rating == 0 {
            create!(GuestEmail::factory().failed() {
                booking: &booking,
                kind: GuestEmailKind::ReviewRequest,
                recipient: email,
                subject: "How was your trip?",
                message: "Would you tell other travellers how it was?",
            })
            .await?;
            continue;
        }

        let reply = reply.map(str::to_owned);
        create!(Review::factory() {
            booking: &booking,
            tour_package_id: departure.tour_package_id,
            rating: rating,
            author: name,
            body: body.map(str::to_owned),
            travelled_on: departure.departs_on,
            replied_at: reply.is_some().then(|| laravel::now().timestamp()),
            reply: reply,
        })
        .await?;
    }

    Ok(())
}

/// One guest asked for an invoice in the name of a company, and another has theirs.
async fn sample_invoices(departure: &Departure) -> laravel::Result<()> {
    let mut bookings = departure.bookings().order_by(Booking::id.asc()).get().await?;
    let written = bookings.pop().or_abort(500)?;
    let mut asked = bookings.swap_remove(0);
    update!(asked {
        invoice_name: "Santos Family Bakery Inc.",
        invoice_address: "12 Mabini Street, Cebu City",
        invoice_tax_number: "987-654-321-00000",
        invoice_asked_at: laravel::now(),
    })
    .await?;
    create!(Invoice::factory() {
        booking: &written,
        number: "0417",
        number_key: "0417",
        issued_on: departure.departs_on,
    })
    .await?;

    Ok(())
}

fn stops<const COUNT: usize>(places: [(&str, f64, f64); COUNT]) -> Vec<Stop> {
    places
        .map(|(name, latitude, longitude)| Stop {
            name: name.to_owned(),
            latitude,
            longitude,
        })
        .to_vec()
}
