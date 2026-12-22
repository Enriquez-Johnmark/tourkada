use laravel::db::seeder;
use laravel::model::create;
use laravel::time::ToSpan;
use laravel::time::civil::date;

use crate::models::{
    AffiliateCode, BirthDate, Booking, BookingSource, Company, Conversation, ConversationMessage, Departure,
    DepartureSchedule, DepartureStatus, ExtraRate, Guest, ItineraryDay, MessageKind, Post, Role, TourPackage, User,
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
                contact_email: "hello@red-carabao.example",
                contact_phone: "+63 917 555 0100",
                address: "12 Rizal Street\nTagbilaran City, Bohol",
                booking_terms: "Bring a valid ID or passport.\nChildren under 12 need an adult with them.",
                cancellation_policy: "Write or call us as early as you can. The fees below depend on the day we hear \
                    from you.",
                takes_online_bookings: true,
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
            summary: "The Chocolate Hills, a river lunch in Loboc and the oldest churches of Bohol, in one easy day.",
        })
        .await?;
        let island = create!(TourPackage::factory().published() {
            title: "Panglao Island Hopping",
            slug: "panglao-island-hopping",
            summary: "Dolphins at sunrise, snorkeling at Balicasag, and lunch on Virgin Island.",
            itinerary: vec![ItineraryDay {
                title: "Out to the islands".into(),
                description: Some("We leave the beach at 6, when the dolphins are out, and are back by 2.".into()),
            }],
            inclusions: vec!["Boat and crew".to_owned(), "Snorkel and mask".into(), "Lunch".into()],
            exclusions: vec!["Island fees".to_owned()],
            meeting_point: "Alona Beach, by the dive shops",
            departure_time: "06:00",
            base_price_centavos: 180_000,
            extra_rates: vec![ExtraRate { name: "Child".into(), price_centavos: 120_000 }],
        })
        .await?;

        let today = philippine_time::today()?;
        let agent = User::query().filter(User::role.eq(Role::Agent)).first_or_fail().await?;
        create!(AffiliateCode::factory() { agent: &agent, code: "PILAR" }).await?;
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
        // Nobody has booked this one yet, so the guests of another trip can move to it...
        create!(Departure::factory().status(DepartureStatus::Scheduled) {
            tour_package: &tour,
            departs_on: today + 26.days(),
            decision_on: today + 19.days(),
        })
        .await?;

        for days in [28, 35] {
            create!(Departure::factory().status(DepartureStatus::Scheduled) {
                tour_package: &island,
                departs_on: today + days.days(),
                decision_on: today + (days - 7).days(),
                departure_time: "06:00",
            })
            .await?;
        }

        create!(DepartureSchedule::factory() {
            tour_package: &tour,
            starts_on: today + 30.days(),
            ends_on: today + 60.days(),
        })
        .await?;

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
            }

            if status != DepartureStatus::Draft {
                sample_bookings(&departure).await?;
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

    let visitor = create!(Booking::factory() { departure: departure, source: BookingSource::Email }).await?;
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
