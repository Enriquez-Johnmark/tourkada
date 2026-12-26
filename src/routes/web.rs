use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::{Head, Preload, Robots};
use laravel::http::middleware::{CacheHeaders, PreventRequestForgery, Throttle, ValidateSignature};
use laravel::prelude::*;

use crate::http::handlers::{
    about_photos, account_passwords, accounts, affiliate_codes, agent, answer_email_retries, audit_logs,
    balance_exceptions, bir_certificates, blackout_dates, boat_closures, boat_departures, boat_photo_positions,
    boat_photos, booking_buttons, booking_cancellations, booking_cash, booking_confirmation_emails,
    booking_confirmations, booking_guests, booking_holds, bookings, cancellation_acceptances, cancellation_dismissals,
    cancelled_days, check_ins, companies, company_admins, company_closures, company_details, company_logos,
    company_suspensions, company_terms, conversation_answers, conversation_assignments, conversation_notes,
    conversation_resolutions, conversations, customers, data_exports, date_change_answers, date_changes,
    demonstrations, departure_bookings, departure_calendars, departure_cancellations, departure_completions,
    departure_confirmation_emails, departure_confirmations, departure_costs, departure_date_changes, departure_emails,
    departure_group_chats, departure_messages, departure_publications, departure_staff, departure_vehicles, departures,
    discount_approvals, discount_refusals, email_accounts, email_tests, first_pages, found_refunds, front_door,
    guest_cancellations, guest_details, guest_details_periods, guest_email_retries, guest_emails, guest_extras,
    guest_lists, help, home, imports, invitations, invoice_details, invoice_exemptions, invoices, lead_guests,
    match_exemptions, money_reports, move_approvals, move_refusals, newsletter_sendings, newsletter_tests, newsletters,
    no_show_overrides, notices, online_matches, online_refunds, package_archives, package_copies,
    package_photo_positions, package_photos, package_publications, packages, passenger_lists, passwords,
    payment_acceptances, payment_accounts, payment_disputes, payment_refusals, payment_tries, payment_way_retirements,
    payment_ways, payments, pictures, place_texts, post_covers, post_publications, posts, public, recovery_codes,
    refunds, reports, review_hidings, reviews, ride_bookings, ride_times, ride_vans, rides, room_guests, rooms,
    schedules, sessions, settings, setup, site_features, site_looks, site_pages, staff, staff_invitations,
    staff_password_resets, staff_sessions, staff_suspensions, staff_two_step, support_access, support_visits,
    tax_details, ticket_checks, trip_reaches, trip_report_photos, trip_report_resolutions, trip_reports, two_step,
    two_step_challenges, vehicle_days, vehicle_offers, vehicle_retirements, vehicles, voucher_acceptances,
    voucher_emails, voucher_lookups, voucher_payments, voucher_proofs, voucher_refunds, voucher_refusals,
    voucher_returns, vouchers, waiting_list_entries, welcome,
};
use crate::http::middleware::{
    end_revoked_sessions, require_admin, require_agent, require_auditor, require_company_site, require_company_staff,
    require_manager, require_open_site, require_own_account, require_own_booking, require_platform_admin,
    require_staff_manager, require_two_step, require_verified_booking,
};

pub fn routes(route: &mut Router, domain: &str) {
    // Each part asks for its own font at once, instead of after the styles have loaded...
    let office_font = Head::new().preload("/fonts/instrument-sans-5.3.1-latin.woff2", Preload::Font);
    let site_font = Head::new().preload("/fonts/mona-sans-5.3.1-latin.woff2", Preload::Font);

    // Tourkada's own website, before any company...
    route.domain(domain).group(|route| {
        route.get("/", welcome::show).with_head(site_font.clone());
        route.post("/demonstration", welcome::store);
        route
            .get("/sign-in", front_door::show)
            .with_head(office_font.clone().title("Find your company").robots(Robots::None));
        route.post("/sign-in", front_door::store);
    });

    route.get("/robots.txt", public::search_engines::robots);

    route
        .with_head(site_font)
        .middleware((require_open_site, require_company_site))
        .group(public_site);

    route
        .with_head(office_font.robots(Robots::None))
        .middleware(require_open_site)
        .group(|route| {
            // Naming the company's address here lets us link to it from the platform's own site...
            route
                .domain(&format!("{{company}}.{domain}"))
                .middleware(ValidateSignature)
                .group(|route| {
                    route
                        .get("/invitations/{id}/{version}", invitations::show)
                        .with_head(Head::new().title("Accept your invitation"));
                    route.post("/invitations/{id}/{version}", invitations::update);
                    route
                        .get("/date-changes/{id}", date_changes::show)
                        .with_head(Head::new().title("Your trip"));
                    route.post("/date-changes/{id}", date_changes::update);
                    route
                        .get("/reviews/{id}", public::my_reviews::show)
                        .with_head(Head::new().title("Review your trip"));
                    route.post("/reviews/{id}", public::my_reviews::store);
                    route.delete("/reviews/{id}", public::my_reviews::destroy);
                    route
                        .get("/my-waiver/{id}", public::my_waivers::show)
                        .with_head(Head::new().title("Sign the waiver"));
                    route.post("/my-waiver/{id}", public::my_waivers::store);
                    route
                        .get("/my-payment/{id}", public::my_payments::show)
                        .with_head(Head::new().title("Pay for your trip"));
                    route.post("/my-payment/{id}", public::my_payments::store);
                    route.post("/my-payment/{id}/online", public::my_online_payments::store);
                    route.get("/my-payment/{id}/online/{reference}", public::my_online_payments::show);
                    route.post("/my-payment/{id}/voucher", public::my_voucher_uses::store);
                    route
                        .get("/my-gift-voucher/{id}", public::my_gift_vouchers::show)
                        .with_head(Head::new().title("Your gift voucher"));
                    route.post("/my-gift-voucher/{id}", public::my_gift_vouchers::store);
                    route.post("/my-gift-voucher/{id}/online", public::my_gift_voucher_payments::store);
                    route.get(
                        "/my-gift-voucher/{id}/online/{reference}",
                        public::my_gift_voucher_payments::show,
                    );
                    route
                        .get("/my-news/{id}", public::my_news::show)
                        .with_head(Head::new().title("News by email"));
                    route.post("/my-news/{id}", public::my_news::update);
                    route.delete("/my-news/{id}", public::my_news::destroy);
                    // An email program has no session, and the signature of the address protects this...
                    route
                        .post("/news-stops/{id}", public::news_stops::store)
                        .without_middleware::<PreventRequestForgery>();
                    route
                        .get("/my-ticket/{id}", public::tickets::show)
                        .with_head(Head::new().title("Your ticket"));
                    route.get("/my-ticket/{id}/calendar", public::ticket_calendars::show);
                    route
                        .get("/my-receipt/{id}", public::my_receipts::show)
                        .with_head(Head::new().title("Payment receipt"));
                    route.get("/support-visits/{id}/{version}", support_visits::show);
                    route.get("/conversations/{id}", public::conversation_links::show);
                });

            // A new picture gets a new name, so a browser never needs to ask again...
            route
                .get("/pictures/{file}", pictures::show)
                .middleware(CacheHeaders::new().private().max_age(365.days()).immutable());

            portal(route, domain);
        });

    route.fallback(async || laravel::abort(404));
}

/// What customers open without an account. Tours can be found by search engines, and bookings can't.
fn public_site(route: &mut Router) {
    route.get("/", public::tours::index);
    route.get("/tours/{slug}", public::tours::show);
    route.get("/destinations", public::destinations::index);
    route.get("/countries/{slug}", public::countries::show);
    route.get("/places/{slug}", public::places::show);
    route.get("/sitemap.xml", public::search_engines::sitemap);
    route
        .get("/exchange-rates", public::exchange_rates::index)
        .middleware(CacheHeaders::new().private().max_age(1.hour()));
    route.get("/contact", public::conversations::create);
    route.get("/about", public::about::show);
    route.get("/our-impact", public::impact::show);
    route.get("/questions", public::questions::index);
    route.get("/reviews", public::reviews::index);
    route.get("/registration", public::registration::show);
    route.get("/private-trips", public::private_trips::create);
    route.get("/boats", public::boats::index);
    route.get("/boats/{slug}", public::boats::show);
    route.get("/vans", public::rides::index);
    route.get("/vans/{slug}", public::rides::show);
    route.get("/gift-vouchers", public::gift_vouchers::create);
    route.get("/news", public::news::create);
    route.get("/blog", public::posts::index);
    route.get("/blog/{slug}", public::posts::show);

    route.with_head(Head::new().robots(Robots::None)).group(|route| {
        route
            .get("/practice-payment/{reference}", public::practice_payments::show)
            .with_head(Head::new().title("Practice payment"));
        route.post("/practice-payment/{reference}", public::practice_payments::store);
        route
            .get("/tickets/{reference}", public::tickets::scan)
            .middleware(Throttle::per_minute(60).bucket("tickets"));
        route
            .get("/book/{departure}", public::bookings::create)
            .middleware(Throttle::per_minute(60).bucket("checkout"))
            .with_head(Head::new().title("Book your trip"));
        route.post("/book/{departure}", public::bookings::store);
        route
            .get("/boats/{slug}/book", public::boat_bookings::create)
            .middleware(Throttle::per_minute(60).bucket("checkout"))
            .with_head(Head::new().title("Book your boat"));
        route.post("/boats/{slug}/book", public::boat_bookings::store);
        route
            .get("/vans/{slug}/book", public::ride_bookings::create)
            .middleware(Throttle::per_minute(60).bucket("checkout"))
            .with_head(Head::new().title("Book your van"));
        route.post("/vans/{slug}/book", public::ride_bookings::store);
        route
            .get("/waiting-list/{departure}", public::waiting_list::create)
            .with_head(Head::new().title("Waiting list"));
        route.post("/waiting-list/{departure}", public::waiting_list::store);
        route.post("/tours/{slug}/date-wishes", public::date_wishes::store);
        route
            .get("/booked", public::bookings::show)
            .with_head(Head::new().title("Your booking"));
        route.post("/contact", public::conversations::store);
        route.post("/private-trips", public::private_trips::store);
        route.post("/gift-vouchers", public::gift_vouchers::store);
        route.post("/gift-vouchers/balance", public::voucher_balances::store);
        route.post("/news", public::news::store);
        route
            .get("/conversation", public::conversations::show)
            .with_head(Head::new().title("Your conversation"));
        route.put("/conversation", public::conversations::update);
        route.delete("/conversation", public::conversations::destroy);
        route.post("/conversation/code", public::conversation_codes::store);
        route.put("/conversation/code", public::conversation_codes::update);
        route
            .get("/my-booking", public::my_bookings::show)
            .with_head(Head::new().title("My booking"));
        route.post("/my-booking", public::my_bookings::store);
        route.delete("/my-booking", public::my_bookings::destroy);
        route.post("/my-booking/code", public::my_booking_codes::store);
        route.put("/my-booking/code", public::my_booking_codes::update);

        route
            .with_head(Head::new().title("My booking"))
            .middleware(require_verified_booking)
            .group(|route| {
                route.put("/my-booking", public::my_bookings::update);
                route.get("/my-booking/guests/create", public::my_guests::create);
                route.post("/my-booking/guests", public::my_guests::store);
                route.get("/my-booking/guests/{guest}/edit", public::my_guests::edit);
                route.put("/my-booking/guests/{guest}", public::my_guests::update);
                route.put("/my-booking/invoice-details", public::my_invoice_details::update);
                route.delete("/my-booking/invoice-details", public::my_invoice_details::destroy);
                route.get("/my-booking/move/create", public::my_moves::create);
                route.post("/my-booking/move", public::my_moves::store);
                route.delete("/my-booking/move", public::my_moves::destroy);
                route.get("/my-booking/cancellation/create", public::my_cancellations::create);
                route.post("/my-booking/cancellation", public::my_cancellations::store);
                route.delete("/my-booking/cancellation", public::my_cancellations::destroy);
            });
    });
}

fn portal(route: &mut Router, domain: &str) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route
            .get("/login", sessions::create)
            .with_head(Head::new().title("Sign in"));
        route.post("/login", sessions::store);
        route
            .get("/two-step", two_step_challenges::create)
            .with_head(Head::new().title("Enter your code"));
        route.post("/two-step", two_step_challenges::store);
        route
            .get("/forgot-password", passwords::create)
            .with_head(Head::new().title("Forgot password"));
        route.post("/forgot-password", passwords::store);
        route
            .get("/reset-password/{token}", passwords::edit)
            .with_head(Head::new().title("Choose a new password"));
        route.post("/reset-password", passwords::update);
    });

    route.middleware((Authenticate, end_revoked_sessions)).group(|route| {
        route.post("/logout", sessions::destroy);
        route.middleware(require_own_account).group(|route| {
            route
                .get("/account/two-step", two_step::show)
                .with_head(Head::new().title("Two-step sign-in"));
            route.post("/account/two-step", two_step::store);
        });

        route
            .middleware(require_two_step)
            .group(|route| company_and_team(route, domain));
    });
}

fn company_and_team(route: &mut Router, domain: &str) {
    route.group(|route| {
        route.get("/portal", home::show).with_head(Head::new().title("Today"));
        route.get("/help", help::index).with_head(Head::new().title("Help"));
        route.get("/help/{topic}", help::show);
        route.middleware(require_own_account).group(|route| {
            route
                .get("/account", accounts::edit)
                .with_head(Head::new().title("Your account"));
            route.put("/account", accounts::update);
            route
                .put("/account/password", account_passwords::update)
                .middleware(Throttle::per_minute(10).bucket("account-password"));
            route
                .delete("/account/two-step", two_step::destroy)
                .middleware(Throttle::per_minute(10).bucket("account-password"));
            route
                .post("/account/recovery-codes", recovery_codes::store)
                .middleware(Throttle::per_minute(10).bucket("account-password"));
        });

        route.middleware(require_company_staff).group(|route| {
            route
                .get("/departures/{departure}/check-in", check_ins::show)
                .with_head(Head::new().title("Check in guests"));
            route
                .get("/departures/{departure}/passengers", passenger_lists::show)
                .with_head(Head::new().title("Passenger list"));
            route.put("/guests/{guest}/check-in", check_ins::update);
            route.post("/bookings/{booking}/cash", booking_cash::store);
            route
                .get("/departures/{departure}/reports", trip_reports::index)
                .with_head(Head::new().title("Trip report"));
            route.post("/departures/{departure}/reports", trip_reports::store);
            route.get("/trip-reports/{trip_report}/photo", trip_report_photos::show);
            route
                .get("/ticket-checks", ticket_checks::show)
                .with_head(Head::new().title("Ticket"));
        });

        route.middleware(require_agent).group(|route| {
            route
                .get("/agent/bookings", agent::bookings::index)
                .with_head(Head::new().title("Bookings"));
            route
                .get("/agent/referrals", agent::referrals::index)
                .with_head(Head::new().title("Referrals"));
            route
                .get("/agent/bookings/create", agent::bookings::create)
                .with_head(Head::new().title("New booking"));
            route
                .get(
                    "/agent/departures/{departure}/bookings/create",
                    agent::departure_bookings::create,
                )
                .with_head(Head::new().title("New booking"));
            route.post(
                "/agent/departures/{departure}/bookings",
                agent::departure_bookings::store,
            );

            route.middleware(require_own_booking).scope_bindings().group(|route| {
                route
                    .get("/agent/bookings/{booking}", agent::bookings::show)
                    .with_head(Head::new().title("Booking"));
                route.put("/agent/bookings/{booking}", agent::bookings::update);
                route.post(
                    "/agent/bookings/{booking}/cancellation-request",
                    agent::cancellation_requests::store,
                );
                route.delete(
                    "/agent/bookings/{booking}/cancellation-request",
                    agent::cancellation_requests::destroy,
                );
                route.post(
                    "/agent/bookings/{booking}/discount-requests",
                    agent::discount_requests::store,
                );
                route.post(
                    "/agent/bookings/{booking}/cancellation",
                    agent::booking_cancellations::store,
                );
                route
                    .get("/agent/bookings/{booking}/guests/create", agent::booking_guests::create)
                    .with_head(Head::new().title("Add a guest"));
                route.post("/agent/bookings/{booking}/guests", agent::booking_guests::store);
                route
                    .get(
                        "/agent/bookings/{booking}/guests/{guest}/edit",
                        agent::booking_guests::edit,
                    )
                    .with_head(Head::new().title("Edit guest"));
                route.put(
                    "/agent/bookings/{booking}/guests/{guest}",
                    agent::booking_guests::update,
                );
            });
        });

        route.middleware(require_manager).group(|route| {
            route.post("/guests/{guest}/no-show-override", no_show_overrides::store);
            route.post("/bookings/{booking}/balance-exception", balance_exceptions::store);
            route
                .get("/departures", departures::index)
                .with_head(Head::new().title("Departures"));
            route
                .get("/departures/calendar", departure_calendars::show)
                .with_head(Head::new().title("Departure calendar"));
            route
                .get("/departures/create", departures::create)
                .with_head(Head::new().title("New departure"));
            route.post("/departures", departures::store);
            route
                .get("/departures/{departure}/edit", departures::edit)
                .with_head(Head::new().title("Edit departure"));
            route.put("/departures/{departure}", departures::update);
            route.delete("/departures/{departure}", departures::destroy);
            route.post("/departures/{departure}/publication", departure_publications::store);
            route.post("/departures/{departure}/confirmation", departure_confirmations::store);
            route.post("/departures/{departure}/completion", departure_completions::store);
            route.post("/departures/{departure}/cancellation", departure_cancellations::store);
            route.get("/cancelled-days/create", cancelled_days::create);
            route.post("/cancelled-days", cancelled_days::store);
            route.put("/departures/{departure}/staff", departure_staff::update);
            route.put("/departures/{departure}/vehicles", departure_vehicles::update);
            route
                .get("/departures/{departure}/rooms", rooms::index)
                .with_head(Head::new().title("Rooms"));
            route.post("/departures/{departure}/rooms", rooms::store);
            route.get("/departures/{departure}/rooms/export", rooms::export);
            route.delete("/departures/{departure}/rooms/{room}", rooms::destroy);
            route
                .get("/payments", payments::index)
                .with_head(Head::new().title("Payments"));
            route.get("/payments/{payment}/proof", payments::show);
            route
                .get("/payments/online", online_matches::index)
                .with_head(Head::new().title("Online payments"));
            route.post("/payments/online", online_matches::store);
            route
                .get("/payments/disputes/{payment_dispute}", payment_disputes::show)
                .with_head(Head::new().title("Dispute"));
            route.post("/online-payments/{online_payment}/refund", found_refunds::store);
            route.post("/online-payments/{online_payment}/exemption", match_exemptions::store);
            route.post("/payments/{payment}/acceptance", payment_acceptances::store);
            route.post("/payments/{payment}/refusal", payment_refusals::store);
            route.post("/bookings/{booking}/payments", payments::store);
            route.post("/bookings/{booking}/refunds", refunds::store);
            route.post("/bookings/{booking}/online-refunds", online_refunds::store);
            route.post("/bookings/{booking}/voucher-payments", voucher_payments::store);
            route.post("/bookings/{booking}/voucher-refunds", voucher_refunds::store);
            route
                .get("/invoices", invoices::index)
                .with_head(Head::new().title("Invoices"));
            route.get("/invoices/export", invoices::export);
            route.delete("/invoices/{invoice}", invoices::destroy);
            route.post("/bookings/{booking}/invoices", invoices::store);
            route.put("/bookings/{booking}/invoice-details", invoice_details::update);
            route.delete("/bookings/{booking}/invoice-details", invoice_details::destroy);
            route.post("/bookings/{booking}/invoice-exemption", invoice_exemptions::store);
            route.delete("/bookings/{booking}/invoice-exemption", invoice_exemptions::destroy);
            route
                .get("/vouchers", vouchers::index)
                .with_head(Head::new().title("Gift vouchers"));
            route
                .get("/vouchers/create", vouchers::create)
                .with_head(Head::new().title("Sell a gift voucher"));
            route.post("/vouchers", vouchers::store);
            route.post("/vouchers/lookup", voucher_lookups::store);
            route
                .get("/vouchers/{gift_voucher}", vouchers::show)
                .with_head(Head::new().title("Gift voucher"));
            route.get("/vouchers/{gift_voucher}/proof", voucher_proofs::show);
            route.post("/vouchers/{gift_voucher}/acceptance", voucher_acceptances::store);
            route.post("/vouchers/{gift_voucher}/refusal", voucher_refusals::store);
            route.post("/vouchers/{gift_voucher}/email", voucher_emails::store);
            route.post("/vouchers/{gift_voucher}/return", voucher_returns::store);
            route
                .get("/newsletters", newsletters::index)
                .with_head(Head::new().title("News by email"));
            route
                .get("/newsletters/create", newsletters::create)
                .with_head(Head::new().title("Write news"));
            route.post("/newsletters", newsletters::store);
            route
                .get("/newsletters/{newsletter}/edit", newsletters::edit)
                .with_head(Head::new().title("News"));
            route.put("/newsletters/{newsletter}", newsletters::update);
            route.delete("/newsletters/{newsletter}", newsletters::destroy);
            route.post("/newsletters/{newsletter}/test", newsletter_tests::store);
            route.post("/newsletters/{newsletter}/sending", newsletter_sendings::store);
            route
                .get("/departures/{departure}/costs", departure_costs::edit)
                .with_head(Head::new().title("Costs and profit"));
            route.put("/departures/{departure}/costs", departure_costs::update);
            route.put("/departures/{departure}/group-chat", departure_group_chats::update);
            route.put("/departures/{departure}/room-guests", room_guests::update);
            route.post("/trip-reports/{trip_report}/resolution", trip_report_resolutions::store);
            route.delete("/trip-reports/{trip_report}", trip_reports::destroy);
            route
                .get("/reports", reports::show)
                .with_head(Head::new().title("Reports"));
            route.get("/reports/export", reports::export);
            route
                .get("/reports/money", money_reports::show)
                .with_head(Head::new().title("Money report"));
            route.get("/reports/money/export", money_reports::export);
            route
                .get("/departures/{departure}/guests", guest_lists::show)
                .with_head(Head::new().title("Guest list"));
            route.get("/departures/{departure}/guests/export", guest_lists::export);
            route.delete(
                "/waiting-list-entries/{waiting_list_entry}",
                waiting_list_entries::destroy,
            );
            route
                .get("/departures/{departure}/date-change", departure_date_changes::show)
                .with_head(Head::new().title("Move guests"));
            route.post("/departures/{departure}/date-change", departure_date_changes::store);
            route.delete("/departures/{departure}/date-change", departure_date_changes::destroy);
            route.put("/date-change-answers/{date_change_answer}", date_change_answers::update);
            route
                .get("/departures/{departure}/emails", departure_emails::show)
                .with_head(Head::new().title("Email guests"));
            route.post(
                "/departures/{departure}/confirmation-emails",
                departure_confirmation_emails::store,
            );
            route.post("/departures/{departure}/messages", departure_messages::store);
            route
                .get("/departures/{departure}/bookings/create", departure_bookings::create)
                .with_head(Head::new().title("New booking"));
            route.post("/departures/{departure}/bookings", departure_bookings::store);

            route
                .get("/bookings", bookings::index)
                .with_head(Head::new().title("Bookings"));
            route
                .get("/bookings/create", bookings::create)
                .with_head(Head::new().title("New booking"));
            route
                .get("/bookings/{booking}", bookings::show)
                .with_head(Head::new().title("Booking"));
            route.put("/bookings/{booking}", bookings::update);
            route.post("/bookings/{booking}/confirmation", booking_confirmations::store);
            route.post(
                "/bookings/{booking}/confirmation-email",
                booking_confirmation_emails::store,
            );
            route.put("/bookings/{booking}/hold", booking_holds::update);
            route.post("/bookings/{booking}/cancellation", booking_cancellations::store);
            route
                .get("/bookings/{booking}/guests/create", booking_guests::create)
                .with_head(Head::new().title("Add a guest"));
            route.post("/bookings/{booking}/guests", booking_guests::store);
            // A guest answers only at the address of their own booking...
            route.scope_bindings().group(|route| {
                route
                    .get("/bookings/{booking}/guests/{guest}/edit", booking_guests::edit)
                    .with_head(Head::new().title("Edit guest"));
                route.put("/bookings/{booking}/guests/{guest}", booking_guests::update);
                route.post(
                    "/bookings/{booking}/guests/{guest}/cancellation",
                    guest_cancellations::store,
                );
                route.put("/bookings/{booking}/guests/{guest}/lead", lead_guests::update);
                route.put("/bookings/{booking}/guests/{guest}/extras", guest_extras::update);
            });

            route.post(
                "/cancellation-requests/{cancellation_request}/acceptance",
                cancellation_acceptances::store,
            );
            route.post(
                "/cancellation-requests/{cancellation_request}/dismissal",
                cancellation_dismissals::store,
            );
            route.post("/move-requests/{move_request}/approval", move_approvals::store);
            route.post("/move-requests/{move_request}/refusal", move_refusals::store);
            route.post(
                "/discount-requests/{discount_request}/approval",
                discount_approvals::store,
            );
            route.post(
                "/discount-requests/{discount_request}/refusal",
                discount_refusals::store,
            );

            route
                .get("/messages", conversations::index)
                .with_head(Head::new().title("Messages"));
            route
                .get("/messages/{conversation}", conversations::show)
                .with_head(Head::new().title("Message"));
            route.post("/messages/{conversation}/answers", conversation_answers::store);
            route.post("/messages/{conversation}/notes", conversation_notes::store);
            route.put("/messages/{conversation}/assignment", conversation_assignments::update);
            route.post("/messages/{conversation}/resolution", conversation_resolutions::store);
            route.delete("/messages/{conversation}/resolution", conversation_resolutions::destroy);
            route.post("/answers/{conversation_message}/retry", answer_email_retries::store);

            route
                .get("/emails", guest_emails::index)
                .with_head(Head::new().title("Emails"));
            route.post("/emails/{guest_email}/retry", guest_email_retries::store);

            route
                .get("/guest-reviews", reviews::index)
                .with_head(Head::new().title("Reviews"));
            route.put("/guest-reviews/{review}", reviews::update);
            route.post("/guest-reviews/{review}/hiding", review_hidings::store);
            route.delete("/guest-reviews/{review}/hiding", review_hidings::destroy);

            route
                .get("/affiliate-codes", affiliate_codes::index)
                .with_head(Head::new().title("Affiliate codes"));
            route
                .get("/affiliate-codes/create", affiliate_codes::create)
                .with_head(Head::new().title("New code"));
            route.post("/affiliate-codes", affiliate_codes::store);
            route
                .get("/affiliate-codes/{affiliate_code}/edit", affiliate_codes::edit)
                .with_head(Head::new().title("Edit code"));
            route.put("/affiliate-codes/{affiliate_code}", affiliate_codes::update);
            route.delete("/affiliate-codes/{affiliate_code}", affiliate_codes::destroy);

            route
                .get("/schedules", schedules::index)
                .with_head(Head::new().title("Schedules"));
            route
                .get("/schedules/create", schedules::create)
                .with_head(Head::new().title("New schedule"));
            route.post("/schedules", schedules::store);
            route
                .get("/schedules/{departure_schedule}/edit", schedules::edit)
                .with_head(Head::new().title("Edit schedule"));
            route.put("/schedules/{departure_schedule}", schedules::update);
            route.delete("/schedules/{departure_schedule}", schedules::destroy);

            route
                .get("/blackout-dates", blackout_dates::index)
                .with_head(Head::new().title("Blackout dates"));
            route.post("/blackout-dates", blackout_dates::store);
            route.delete("/blackout-dates/{blackout_date}", blackout_dates::destroy);

            route
                .get("/customers", customers::index)
                .with_head(Head::new().title("Customers"));
            route
                .get("/customers/{guest}", customers::show)
                .with_head(Head::new().title("Customer"));

            route
                .get("/vehicles", vehicles::index)
                .with_head(Head::new().title("Vans and boats"));
            route.post("/vehicles", vehicles::store);
            route
                .get("/vehicles/{vehicle}/edit", vehicles::edit)
                .with_head(Head::new().title("Edit van or boat"));
            route.put("/vehicles/{vehicle}", vehicles::update);
            route.post("/vehicles/{vehicle}/retirement", vehicle_retirements::store);
            route.delete("/vehicles/{vehicle}/retirement", vehicle_retirements::destroy);
            route
                .get("/vehicles/{vehicle}/offer", vehicle_offers::edit)
                .with_head(Head::new().title("Whole boat"));
            route.put("/vehicles/{vehicle}/offer", vehicle_offers::update);
            route
                .get("/vehicles/{vehicle}/days", vehicle_days::show)
                .with_head(Head::new().title("Days of the van or boat"));
            route.post("/vehicles/{vehicle}/departures", boat_departures::store);
            route.put("/departures/{departure}/boat-day", boat_departures::update);
            route.post("/vehicles/{vehicle}/closures", boat_closures::store);
            route.delete("/boat-closures/{boat_closure}", boat_closures::destroy);
            route.post("/vehicles/{vehicle}/photos", boat_photos::store);
            route.put("/boat-photos/{boat_photo}", boat_photos::update);
            route.delete("/boat-photos/{boat_photo}", boat_photos::destroy);
            route.put("/boat-photos/{boat_photo}/position", boat_photo_positions::update);

            route
                .get("/rides", rides::index)
                .with_head(Head::new().title("Private vans"));
            route
                .get("/rides/create", rides::create)
                .with_head(Head::new().title("New ride"));
            route.post("/rides", rides::store);
            route
                .get("/rides/{ride}/edit", rides::edit)
                .with_head(Head::new().title("Edit ride"));
            route.put("/rides/{ride}", rides::update);
            route.delete("/rides/{ride}", rides::destroy);
            route
                .get("/ride-bookings/create", ride_bookings::create)
                .with_head(Head::new().title("Book a van"));
            route.post("/ride-bookings", ride_bookings::store);
            route.put("/departures/{departure}/ride-time", ride_times::update);
            route.put("/departures/{departure}/ride-van", ride_vans::update);

            route
                .get("/packages", packages::index)
                .with_head(Head::new().title("Packages"));
            route
                .get("/packages/create", packages::create)
                .with_head(Head::new().title("New package"));
            route.post("/packages", packages::store);
            route
                .get("/packages/{tour_package}/edit", packages::edit)
                .with_head(Head::new().title("Edit package"));
            route.put("/packages/{tour_package}", packages::update);
            route.post("/packages/{tour_package}/copies", package_copies::store);
            route.post("/packages/{tour_package}/publication", package_publications::store);
            route.delete("/packages/{tour_package}/publication", package_publications::destroy);
            route.post("/packages/{tour_package}/archive", package_archives::store);
            route.delete("/packages/{tour_package}/archive", package_archives::destroy);
            route.post("/packages/{tour_package}/photos", package_photos::store);
            route.put("/package-photos/{package_photo}", package_photos::update);
            route.delete("/package-photos/{package_photo}", package_photos::destroy);
            route.put(
                "/package-photos/{package_photo}/position",
                package_photo_positions::update,
            );

            route.get("/posts", posts::index).with_head(Head::new().title("Blog"));
            route
                .get("/posts/create", posts::create)
                .with_head(Head::new().title("New post"));
            route.post("/posts", posts::store);
            route
                .get("/posts/{post}/edit", posts::edit)
                .with_head(Head::new().title("Edit post"));
            route.put("/posts/{post}", posts::update);
            route.delete("/posts/{post}", posts::destroy);
            route.post("/posts/{post}/publication", post_publications::store);
            route.delete("/posts/{post}/publication", post_publications::destroy);
            route.post("/posts/{post}/cover", post_covers::store);
            route.delete("/posts/{post}/cover", post_covers::destroy);
        });

        route.middleware(require_staff_manager).group(|route| {
            route.get("/staff", staff::index).with_head(Head::new().title("Staff"));
            route
                .get("/staff/create", staff::create)
                .with_head(Head::new().title("Invite someone"));
            route.post("/staff", staff::store);
            route
                .get("/staff/{user}/edit", staff::edit)
                .with_head(Head::new().title("Edit staff"));
            route.put("/staff/{user}", staff::update);
            route.delete("/staff/{user}", staff::destroy);
            route.post("/staff/{user}/suspension", staff_suspensions::store);
            route.delete("/staff/{user}/suspension", staff_suspensions::destroy);
            route.post("/staff/{user}/invitation", staff_invitations::store);
            route.post("/staff/{user}/password-reset", staff_password_resets::store);
            route.delete("/staff/{user}/sessions", staff_sessions::destroy);
            route.delete("/staff/{user}/two-step", staff_two_step::destroy);
        });

        route.middleware(require_admin).group(|route| {
            route
                .get("/setup", setup::show)
                .with_head(Head::new().title("Set up your company"));
            route
                .get("/settings", settings::index)
                .with_head(Head::new().title("Settings"));
            route
                .get("/settings/company", company_details::edit)
                .with_head(Head::new().title("Company details"));
            route.put("/settings/company", company_details::update);
            route
                .get("/settings/terms", company_terms::edit)
                .with_head(Head::new().title("Terms and cancellation fees"));
            route.put("/settings/terms", company_terms::update);
            route
                .get("/settings/site/features", site_features::edit)
                .with_head(Head::new().title("What your site offers"));
            route.put("/settings/site/features", site_features::update);
            route.post("/settings/logo", company_logos::store);
            route.delete("/settings/logo", company_logos::destroy);
            route
                .get("/settings/site", site_pages::edit)
                .with_head(Head::new().title("About, impact and questions"));
            route.put("/settings/site", site_pages::update);
            route.post("/settings/site/photo", about_photos::store);
            route.delete("/settings/site/photo", about_photos::destroy);
            route
                .get("/settings/site/first-page", first_pages::edit)
                .with_head(Head::new().title("First page of your site"));
            route.post("/settings/site/first-page", first_pages::update);
            route
                .get("/settings/site/look", site_looks::edit)
                .with_head(Head::new().title("Look of your site"));
            route.put("/settings/site/look", site_looks::update);
            route
                .get("/settings/site/places", place_texts::index)
                .with_head(Head::new().title("Where you run trips"));
            route.put("/settings/site/places", trip_reaches::update);
            route
                .get("/settings/site/places/{slug}/edit", place_texts::edit)
                .with_head(Head::new().title("Text about a place"));
            route.put("/settings/site/places/{slug}", place_texts::update);
            route
                .get("/settings/tax", tax_details::edit)
                .with_head(Head::new().title("Tax and receipts"));
            route.put("/settings/tax", tax_details::update);
            route.post("/settings/tax/certificate", bir_certificates::store);
            route.delete("/settings/tax/certificate", bir_certificates::destroy);
            route
                .get("/settings/email", email_accounts::edit)
                .with_head(Head::new().title("Your email service"));
            route.post("/settings/email", email_accounts::store);
            route.put("/settings/email", email_accounts::update);
            route.delete("/settings/email", email_accounts::destroy);
            route.post("/settings/email/tests", email_tests::store);
            route
                .get("/settings/payments", payment_ways::index)
                .with_head(Head::new().title("How guests pay"));
            route.put("/settings/payments", payment_ways::update_balance);
            route.put("/settings/payments/refund-limit", payment_ways::update_refund_limit);
            route
                .get("/settings/payments/online", payment_accounts::create)
                .with_head(Head::new().title("Paying online"));
            route.post("/settings/payments/online", payment_accounts::store);
            route.delete("/settings/payments/online", payment_accounts::destroy);
            route.post("/settings/payments/online/tries", payment_tries::store);
            route.get("/settings/payments/online/tries/{reference}", payment_tries::show);
            route.post("/settings/payments/ways", payment_ways::store);
            route
                .get("/settings/payments/ways/{payment_way}", payment_ways::edit)
                .with_head(Head::new().title("How guests pay"));
            route.post("/settings/payments/ways/{payment_way}", payment_ways::update);
            route.post(
                "/settings/payments/ways/{payment_way}/retirement",
                payment_way_retirements::store,
            );
            route.delete(
                "/settings/payments/ways/{payment_way}/retirement",
                payment_way_retirements::destroy,
            );
            route
                .get("/settings/button", booking_buttons::show)
                .with_head(Head::new().title("Booking button"));
            route
                .get("/settings/support", support_access::show)
                .with_head(Head::new().title("Support access"));
            route.post("/settings/support", support_access::store);
            route.delete("/settings/support", support_access::destroy);
            route
                .get("/settings/guest-details", guest_details::show)
                .with_head(Head::new().title("Guests' details"));
            route.put("/settings/guest-details", guest_details_periods::update);
            route.delete("/settings/guest-details", guest_details::destroy);
            route.get("/settings/guest-details/download", guest_details::download);
            route
                .get("/settings/import", imports::show)
                .with_head(Head::new().title("Bring your data along"));
            route.post("/settings/import", imports::store);
            route
                .get("/settings/export", data_exports::show)
                .with_head(Head::new().title("Download your data"));
            route
                .post("/settings/export", data_exports::store)
                .middleware(Throttle::per_minute(10).bucket("account-password"));
            route
                .domain(&format!("{{company}}.{domain}"))
                .middleware(ValidateSignature)
                .group(|route| {
                    route.get("/settings/export/download", data_exports::download);
                });
        });

        route.middleware(require_auditor).group(|route| {
            route
                .get("/audit-log", audit_logs::index)
                .with_head(Head::new().title("Audit log"));
        });

        route.middleware(require_platform_admin).group(|route| {
            route
                .get("/companies", companies::index)
                .with_head(Head::new().title("Companies"));
            route
                .get("/companies/create", companies::create)
                .with_head(Head::new().title("Add a company"));
            route.post("/companies", companies::store);
            route
                .get("/companies/{company}", companies::show)
                .with_head(Head::new().title("Company"));
            route.post("/companies/{company}/admins", company_admins::store);
            route.post("/companies/{company}/support-visits", support_visits::store);
            route.post("/companies/{company}/suspension", company_suspensions::store);
            route.delete("/companies/{company}/suspension", company_suspensions::destroy);
            route.post("/companies/{company}/closure", company_closures::store);
            route.delete("/companies/{company}/closure", company_closures::destroy);
            route
                .get("/demonstrations", demonstrations::index)
                .with_head(Head::new().title("Requests for a demonstration"));
            route.delete("/demonstrations/{demonstration_request}", demonstrations::destroy);
            route
                .get("/notices", notices::index)
                .with_head(Head::new().title("Notices"));
            route.post("/notices", notices::store);
            route.delete("/notices/{notice}", notices::destroy);
        });
    });
}
