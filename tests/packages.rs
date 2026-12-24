use app::models::{ActivityLevel, AuditAction, AuditLog, PackageStatus, TourPackage, User};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

fn form(changes: Value) -> Value {
    let mut form = json!({
        "title": "Bohol Day Tour",
        "slug": "bohol-day-tour",
        "summary": "Chocolate Hills and the river.",
        "itinerary": [{ "title": "Chocolate Hills", "description": "Morning visit." }],
        "inclusions": ["Lunch"],
        "exclusions": [],
        "check_in_info": null,
        "briefing_info": null,
        "meeting_point": "Tagbilaran Pier",
        "departure_time": "08:00",
        "arrival_time": "17:00",
        "base_price_centavos": 250_050,
        "extra_rates": [{ "name": "Child", "price_centavos": 150_000 }],
        "downpayment_type": "percent",
        "downpayment_percent": 30,
        "downpayment_centavos": null,
        "non_refundable_centavos": 0,
        "min_pax": 4,
        "max_pax": 12,
        "booking_cutoff_hours": 24,
        "decision_days": 7,
        "seo_title": null,
        "seo_description": null,
    });

    for (field, value) in changes.as_object().unwrap() {
        form[field] = value.clone();
    }

    form
}

#[laravel::test]
async fn a_manager_creates_a_draft_with_exact_prices(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;

    app.post("/packages")
        .json(form(json!({})))
        .acting_as(&manager)
        .await
        .assert_redirect();

    let package = TourPackage::query().first().await?.unwrap();
    assert_eq!(package.status, PackageStatus::Draft);
    assert_eq!(package.base_price_centavos, 250_050);
    assert_eq!(package.extra_rates[0].price_centavos, 150_000);
    assert_eq!(package.itinerary[0].title, "Chocolate Hills");

    app.assert_database_has(
        "audit_logs",
        json!({ "action": "package_created", "actor_id": manager.id, "subject_id": package.id }),
    )
    .await;

    Ok(())
}

fn stop(name: &str, latitude: f64, longitude: f64) -> Value {
    json!({ "name": name, "latitude": latitude, "longitude": longitude })
}

fn day(details: Value) -> Value {
    let mut day = json!({ "title": "To Anda" });

    for (field, value) in details.as_object().unwrap() {
        day[field] = value.clone();
    }

    json!({ "itinerary": [day] })
}

#[laravel::test]
async fn a_day_has_stops_meals_and_a_bed(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;
    let details = json!({
        "stops": [stop("Tagbilaran Pier", 9.6496, 123.8515), stop("Anda", 9.746, 124.5767)],
        "meals": ["breakfast", "lunch"],
        "stay": "Beach inn in Anda",
    });

    app.post("/packages")
        .json(form(day(details.clone())))
        .acting_as(&manager)
        .await
        .assert_redirect();

    let package = TourPackage::query().first().await?.unwrap();
    let mut saved = serde_json::to_value(&package.itinerary[0]).unwrap();
    assert_eq!(saved["title"], "To Anda");

    for (field, value) in details.as_object().unwrap() {
        assert_eq!(&saved[field].take(), value, "{field}");
    }

    Ok(())
}

#[laravel::test]
async fn a_package_from_before_the_route_map_still_works(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().published().create().await?;
    db::query!(
        r#"UPDATE tour_packages SET itinerary = '[{{"title": "Chocolate Hills", "description": "Morning visit."}}]'"#
    )
    .update()
    .await?;

    app.get(format!("/tours/{}", package.slug))
        .await
        .assert_inertia()
        .equals("tour.itinerary.0.title", "Chocolate Hills")
        .has_count("tour.itinerary.0.stops", 0)
        .has_count("tour.itinerary.0.meals", 0)
        .equals("tour.itinerary.0.stay", json!(null));

    // Saving it again without a change to its days doesn't count as one in the audit log...
    app.put(format!("/packages/{}", package.id))
        .json(form(json!({ "slug": package.slug, "title": "Hills at sunrise" })))
        .acting_as(&manager)
        .await
        .assert_redirect();
    let entry = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::PackageUpdated))
        .first_or_fail()
        .await?;
    let after = entry.after.unwrap();
    assert_eq!(after["title"], "Hills at sunrise");
    assert!(after.get("itinerary").is_none(), "{after:?}");

    Ok(())
}

#[laravel::test]
async fn impossible_packages_are_refused(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;
    TourPackage::factory()
        .state(|package, _| package.slug("taken"))
        .create()
        .await?;

    let cases = [
        (json!({ "title": "" }), "title"),
        (json!({ "slug": "taken" }), "slug"),
        (json!({ "slug": "not a slug!" }), "slug"),
        (json!({ "base_price_centavos": -1 }), "base_price_centavos"),
        (json!({ "base_price_centavos": null }), "base_price_centavos"),
        (json!({ "min_pax": 0 }), "min_pax"),
        (json!({ "min_pax": 13 }), "max_pax"),
        (json!({ "departure_time": "25:00" }), "departure_time"),
        (json!({ "downpayment_percent": null }), "downpayment_percent"),
        (json!({ "downpayment_percent": 100 }), "downpayment_percent"),
        (json!({ "downpayment_centavos": 5000 }), "downpayment_centavos"),
        (json!({ "downpayment_type": "full" }), "downpayment_percent"),
        (
            json!({ "downpayment_type": "fixed", "downpayment_percent": null, "downpayment_centavos": 250_051 }),
            "downpayment_centavos",
        ),
        (json!({ "non_refundable_centavos": 250_051 }), "non_refundable_centavos"),
        (
            json!({ "local_fees": [{ "name": "Park", "price_centavos": 250_051, "paid": "in_price" }] }),
            "local_fees",
        ),
        (json!({ "itinerary": [{ "title": "" }] }), "itinerary.0.title"),
        (day(json!({ "stay": "x".repeat(101) })), "itinerary.0.stay"),
        (day(json!({ "meals": ["lunch", "lunch"] })), "itinerary.0.meals"),
        (
            day(json!({ "stops": vec![stop("Anda", 9.746, 124.5767); 11] })),
            "itinerary.0.stops",
        ),
        (
            day(json!({ "stops": [stop("", 9.746, 124.5767)] })),
            "itinerary.0.stops.0.name",
        ),
        (
            day(json!({ "stops": [{ "name": "Anda" }] })),
            "itinerary.0.stops.0.latitude",
        ),
        // Tokyo, and Anda with its numbers the wrong way round.
        (
            day(json!({ "stops": [stop("Tokyo", 35.68, 139.69)] })),
            "itinerary.0.stops.0.longitude",
        ),
        (
            day(json!({ "stops": [stop("Anda", 124.5767, 9.746)] })),
            "itinerary.0.stops.0.latitude",
        ),
        (
            json!({ "extra_rates": [{ "name": "Child", "price_centavos": -1 }] }),
            "extra_rates.0.price_centavos",
        ),
    ];

    for (changes, field) in cases {
        app.post("/packages")
            .json(form(changes))
            .acting_as(&manager)
            .await
            .assert_invalid(&[field]);
    }

    app.assert_database_count("tour_packages", 1).await;

    Ok(())
}

#[laravel::test]
async fn each_downpayment_policy_can_be_saved(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;

    for (slug, policy, percent, amount) in [
        ("percent", "percent", json!(30), json!(null)),
        ("fixed", "fixed", json!(null), json!(100_000)),
        ("full", "full", json!(null), json!(null)),
    ] {
        app.post("/packages")
            .json(form(json!({
                "slug": slug,
                "downpayment_type": policy,
                "downpayment_percent": percent,
                "downpayment_centavos": amount,
            })))
            .acting_as(&manager)
            .await
            .assert_redirect();
    }

    app.assert_database_count("tour_packages", 3).await;

    Ok(())
}

#[laravel::test]
async fn an_edit_records_only_what_changed(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;
    app.post("/packages").json(form(json!({}))).acting_as(&manager).await;
    let package = TourPackage::query().first().await?.unwrap();
    let path = format!("/packages/{}", package.id);

    app.put(&path)
        .json(form(json!({})))
        .acting_as(&manager)
        .await
        .assert_redirect();
    app.assert_database_missing("audit_logs", json!({ "action": "package_updated" }))
        .await;

    app.put(&path)
        .json(form(json!({ "base_price_centavos": 300_000 })))
        .acting_as(&manager)
        .await
        .assert_redirect();

    let entry = AuditLog::query().order_by(AuditLog::id.desc()).first().await?.unwrap();
    assert_eq!(entry.before, Some(json!({ "base_price_centavos": 250_050 })));
    assert_eq!(entry.after, Some(json!({ "base_price_centavos": 300_000 })));

    Ok(())
}

#[laravel::test]
async fn an_incomplete_package_cannot_be_published(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;
    let package = TourPackage::factory()
        .state(|package, _| package.meeting_point(None::<String>))
        .create()
        .await?;

    app.post(format!("/packages/{}/publication", package.id))
        .acting_as(&manager)
        .await
        .assert_invalid_messages(&[("status", "a meeting point")]);

    assert_eq!(
        TourPackage::find_or_fail(package.id).await?.status,
        PackageStatus::Draft
    );

    Ok(())
}

#[laravel::test]
async fn a_published_package_cannot_lose_required_details(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().create().await?;
    app.post(format!("/packages/{}/publication", package.id))
        .acting_as(&manager)
        .await;

    app.put(format!("/packages/{}", package.id))
        .json(form(json!({ "meeting_point": null })))
        .acting_as(&manager)
        .await
        .assert_invalid(&["status"]);

    let package = TourPackage::find_or_fail(package.id).await?;
    assert_eq!(package.status, PackageStatus::Published);
    assert_eq!(package.meeting_point.as_deref(), Some("Tagbilaran Pier"));

    Ok(())
}

#[laravel::test]
async fn a_package_moves_through_its_states(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().create().await?;
    let publication = format!("/packages/{}/publication", package.id);
    let archive = format!("/packages/{}/archive", package.id);
    let status = async || {
        TourPackage::find_or_fail(package.id)
            .await
            .map(|package| package.status)
    };

    app.post(&publication).acting_as(&manager).await.assert_redirect();
    assert_eq!(status().await?, PackageStatus::Published);

    app.post(&archive).acting_as(&manager).await.assert_redirect();
    assert_eq!(status().await?, PackageStatus::Archived);

    app.post(&publication)
        .acting_as(&manager)
        .await
        .assert_invalid(&["status"]);
    assert_eq!(status().await?, PackageStatus::Archived);

    app.delete(&archive).acting_as(&manager).await.assert_redirect();
    assert_eq!(status().await?, PackageStatus::Draft);

    app.assert_database_count("audit_logs", 3).await;

    Ok(())
}

#[laravel::test]
async fn field_staff_cannot_change_packages(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let field_staff = User::factory().field_staff().create().await?;
    let package = TourPackage::factory().create().await?;
    let path = format!("/packages/{}", package.id);

    app.post("/packages")
        .json(form(json!({})))
        .acting_as(&field_staff)
        .await
        .assert_forbidden();
    app.get(format!("{path}/edit"))
        .acting_as(&field_staff)
        .await
        .assert_forbidden();
    app.put(&path)
        .json(form(json!({})))
        .acting_as(&field_staff)
        .await
        .assert_forbidden();

    for action in ["publication", "archive"] {
        app.post(format!("{path}/{action}"))
            .acting_as(&field_staff)
            .await
            .assert_forbidden();
        app.delete(format!("{path}/{action}"))
            .acting_as(&field_staff)
            .await
            .assert_forbidden();
    }

    Ok(())
}

#[laravel::test]
async fn archived_packages_leave_the_main_list(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;
    TourPackage::factory().create().await?;
    TourPackage::factory()
        .state(|package, _| package.status(PackageStatus::Archived))
        .create()
        .await?;

    for path in ["/packages", "/packages?status=archived"] {
        app.get(path)
            .acting_as(&manager)
            .await
            .assert_inertia()
            .has_count("packages.data", 1);
    }

    Ok(())
}

#[laravel::test]
async fn a_place_or_kind_keeps_the_spelling_it_already_has(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;
    create!(TourPackage::factory() { place: "Bohol", kinds: vec!["Diving".to_owned()] }).await?;

    app.post("/packages")
        .json(form(
            json!({ "place": "bohol", "kinds": ["DIVING", "Whales", "whales"] }),
        ))
        .acting_as(&manager)
        .await
        .assert_redirect();
    let package = TourPackage::query()
        .filter(TourPackage::slug.eq("bohol-day-tour"))
        .first_or_fail()
        .await?;
    assert_eq!(package.place.as_deref(), Some("Bohol"));
    assert_eq!(*package.kinds, ["Diving", "Whales"]);

    app.post("/packages")
        .json(form(
            json!({ "slug": "other", "kinds": ["a", "b", "c", "d", "e", "f"] }),
        ))
        .acting_as(&manager)
        .await
        .assert_invalid(&["kinds"]);

    Ok(())
}

#[laravel::test]
async fn a_manager_says_how_active_a_trip_is_and_names_its_highlights(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().published().create().await?;
    let save = async |changes: Value| {
        app.put(format!("/packages/{}", package.id))
            .json(form(changes))
            .acting_as(&manager)
            .await
    };

    save(json!({ "activity_level": "deadly" }))
        .await
        .assert_invalid(&["activity_level"]);
    save(json!({ "highlights": ["a", "b", "c", "d", "e", "f", "g"] }))
        .await
        .assert_invalid(&["highlights"]);
    save(json!({ "highlights": ["x".repeat(121)] }))
        .await
        .assert_invalid(&["highlights.0"]);

    save(json!({ "activity_level": "moderate", "highlights": ["Sunrise over the hills"] }))
        .await
        .assert_redirect();
    let package = TourPackage::find_or_fail(package.id).await?;
    assert_eq!(package.activity_level, Some(ActivityLevel::Moderate));
    assert_eq!(*package.highlights, ["Sunrise over the hills"]);

    // Guests read both on the trip's page...
    app.get("/tours/bohol-day-tour")
        .await
        .assert_inertia()
        .equals("tour.activity_level", "moderate")
        .equals("tour.highlights", json!(["Sunrise over the hills"]));

    // ...and neither is needed.
    save(json!({ "activity_level": null, "highlights": [] }))
        .await
        .assert_redirect();
    app.get("/tours/bohol-day-tour")
        .await
        .assert_inertia()
        .equals("tour.activity_level", Value::Null)
        .equals("tour.highlights", json!([]));

    Ok(())
}

#[laravel::test]
async fn a_trip_has_videos_from_youtube_and_vimeo(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().published().create().await?;
    let save = async |videos: Value| {
        app.put(format!("/packages/{}", package.id))
            .json(form(json!({ "videos": videos })))
            .acting_as(&manager)
            .await
    };
    let video = |url: &str| json!({ "title": "The river", "url": url });

    for (videos, field) in [
        (json!([video("https://example.com/river.mp4")]), "videos.0.url"),
        (
            json!([{ "title": "", "url": "https://youtu.be/aBcDe-_1234" }]),
            "videos.0.title",
        ),
        (
            json!(
                (1..=5)
                    .map(|n| video(&format!("https://vimeo.com/12345678{n}")))
                    .collect::<Vec<_>>()
            ),
            "videos",
        ),
        // The same video twice.
        (
            json!([
                video("https://youtu.be/aBcDe-_1234"),
                video("https://www.youtube.com/watch?v=aBcDe-_1234")
            ]),
            "videos.1.url",
        ),
    ] {
        save(videos).await.assert_invalid(&[field]);
    }

    save(json!([
        video("https://youtu.be/aBcDe-_1234"),
        video("https://vimeo.com/123456789")
    ]))
    .await
    .assert_redirect();
    let page = app.get("/tours/bohol-day-tour").await;
    page.assert_inertia()
        .has_count("tour.videos", 2)
        .equals("tour.videos.0.site", "YouTube")
        .equals(
            "tour.videos.1.src",
            "https://player.vimeo.com/video/123456789?autoplay=1&dnt=1",
        );
    let policy = page.header("content-security-policy").unwrap_or_default().to_owned();
    assert!(policy.contains("frame-src https://www.youtube-nocookie.com https://player.vimeo.com;"));

    Ok(())
}

#[laravel::test]
async fn a_manager_says_who_a_trip_suits(app: Application) -> laravel::Result<()> {
    app::testing::red_carabao().await?;
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().published().create().await?;
    let save = async |changes: Value| {
        app.put(format!("/packages/{}", package.id))
            .json(form(changes))
            .acting_as(&manager)
            .await
    };

    for field in ["good_for", "not_for"] {
        save(json!({ field: ["a", "b", "c", "d", "e", "f", "g"] }))
            .await
            .assert_invalid(&[field]);
        save(json!({ field: ["x".repeat(121)] }))
            .await
            .assert_invalid(&[&format!("{field}.0")]);
    }

    save(json!({ "good_for": ["Early risers"], "not_for": ["Children under 7"] }))
        .await
        .assert_redirect();
    app.get("/tours/bohol-day-tour")
        .await
        .assert_inertia()
        .equals("tour.good_for", json!(["Early risers"]))
        .equals("tour.not_for", json!(["Children under 7"]));

    // Neither is needed...
    save(json!({})).await.assert_redirect();
    app.get("/tours/bohol-day-tour")
        .await
        .assert_inertia()
        .equals("tour.good_for", json!([]))
        .equals("tour.not_for", json!([]));

    Ok(())
}
