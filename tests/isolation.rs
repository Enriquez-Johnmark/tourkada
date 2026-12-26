//! W1.8: every route is listed in `ROUTES` with who may use it. The tests below open each one with another company's
//! records, as each role and signed out. `every_route_is_listed` fails when a route is added without a line here.

use std::collections::BTreeSet;

use app::actions::audit;
use app::help;
use app::models::{
    AffiliateCode, AuditAction, BlackoutDate, BoatClosure, BoatPhoto, Booking, CancellationRequest, Company,
    Conversation, ConversationMessage, ConversationStatus, DateChange, DateChangeAnswer, Departure, DepartureSchedule,
    DepartureStatus, DiscountRequest, GiftVoucher, Guest, GuestEmail, HiddenBecause, Invoice, MoveRequest, Newsletter,
    Notice, OnlinePayment, PackagePhoto, Payment, PaymentAccount, PaymentDispute, PaymentWay, PlaceText, Post,
    ReportPhoto, Review, Ride, Role, Room, TourPackage, TripReport, User, Vehicle, WaitingListEntry,
};
use app::tenancy::{self, Tenant};
use app::testing::{Neighbour, isla_verde, red_carabao, with_tax_details};
use laravel::db::Json;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::{db, mail, storage};

const PLATFORM: &str = "http://admin.tourkada.test";

#[derive(Clone, Copy, PartialEq)]
enum Access {
    /// Works without signing in. The reason says why it is safe, and where that is tested.
    Public(&'static str),
    SignedIn,
    Agent,
    /// Everyone who works at the company. Field staff see only their own trips.
    CompanyStaff,
    Manager,
    Admin,
    /// A company's Admins, and the Tourkada team for itself.
    StaffManager,
    /// A company's Admins, and the Tourkada team for its own history.
    Auditor,
    Platform,
    /// Everyone but a visiting team member.
    OwnAccount,
}

use Access::{Admin, Agent, Auditor, CompanyStaff, Manager, OwnAccount, Platform, Public, SignedIn, StaffManager};

const ROUTES: &[(&str, &str, Access)] = &[
    (
        "GET",
        "{company}.tourkada.test/support-visits/{id}/{version}",
        Public("signed for one company, and used once: a_visit_link_works_once_and_only_at_its_company"),
    ),
    (
        "GET",
        "tourkada.test/",
        Public("Tourkada's own website, before any company"),
    ),
    (
        "POST",
        "tourkada.test/demonstration",
        Public("only adds a request that the Tourkada team can read: tests/demonstrations.rs"),
    ),
    (
        "GET",
        "tourkada.test/sign-in",
        Public("the front door, before any company"),
    ),
    (
        "POST",
        "tourkada.test/sign-in",
        Public("sends people to a company's address"),
    ),
    (
        "GET",
        "{company}.tourkada.test/invitations/{id}/{version}",
        Public("signed for one company: an_invitation_or_password_link_works_only_at_its_own_company"),
    ),
    (
        "POST",
        "{company}.tourkada.test/invitations/{id}/{version}",
        Public("signed for one company: an_invitation_or_password_link_works_only_at_its_own_company"),
    ),
    (
        "GET",
        "{company}.tourkada.test/date-changes/{id}",
        Public("signed for one booking of one company: a_changed_link_is_refused"),
    ),
    (
        "POST",
        "{company}.tourkada.test/date-changes/{id}",
        Public("signed for one booking of one company: a_changed_link_is_refused"),
    ),
    (
        "GET",
        "/pictures/{file}",
        Public("pictures for the public site, from this company's folder: a_picture_opens_only_at_its_own_company"),
    ),
    ("GET", "/login", Public("the sign-in form")),
    (
        "POST",
        "/login",
        Public("checks this company's accounts: the_same_email_is_a_separate_account_at_each_company"),
    ),
    ("GET", "/two-step", Public("asks for the second step of a sign-in")),
    (
        "POST",
        "/two-step",
        Public("needs a password first: a_password_alone_signs_nobody_in"),
    ),
    ("GET", "/forgot-password", Public("the form")),
    ("POST", "/forgot-password", Public("answers the same for every address")),
    ("GET", "/reset-password/{token}", Public("the form")),
    ("POST", "/reset-password", Public("needs the emailed token")),
    (
        "GET|POST",
        "/_workflow/resume",
        Public("the framework's own, signed. We have no workflows"),
    ),
    ("GET", "/{fallback}", Public("answers 404")),
    ("GET", "/exchange-rates", Public("the same rates for everyone")),
    (
        "GET",
        "/",
        Public("the company's published trips: the_site_shows_only_its_own_company"),
    ),
    (
        "GET",
        "/robots.txt",
        Public("where the sitemap is: search_engines_find_every_public_page_and_nothing_else"),
    ),
    (
        "GET",
        "/sitemap.xml",
        Public("addresses of public pages: search_engines_find_every_public_page_and_nothing_else"),
    ),
    (
        "GET",
        "{company}.tourkada.test/conversations/{id}",
        Public("signed for one conversation: a_link_for_another_company_opens_nothing"),
    ),
    ("GET", "/contact", Public("the form")),
    (
        "POST",
        "/contact",
        Public("writes to this company: a_question_reaches_only_its_own_company"),
    ),
    (
        "GET",
        "/conversation",
        Public("only what this browser opened: a_conversation_needs_its_link_or_a_code"),
    ),
    (
        "PUT",
        "/conversation",
        Public("only what this browser opened: a_conversation_needs_its_link_or_a_code"),
    ),
    (
        "DELETE",
        "/conversation",
        Public("only what this browser opened: a_conversation_needs_its_link_or_a_code"),
    ),
    (
        "POST",
        "/conversation/code",
        Public("needs a code from its email: a_conversation_needs_its_link_or_a_code"),
    ),
    (
        "PUT",
        "/conversation/code",
        Public("needs a code from its email: a_conversation_needs_its_link_or_a_code"),
    ),
    (
        "GET",
        "/about",
        Public("what the company wrote: the_pages_of_another_company_stay_there"),
    ),
    (
        "GET",
        "/our-impact",
        Public("what the company wrote: the_pages_of_another_company_stay_there"),
    ),
    (
        "POST",
        "/tours/{slug}/date-wishes",
        Public("trips on the site: only_a_trip_on_the_site_takes_wishes"),
    ),
    (
        "GET",
        "/questions",
        Public("what the company wrote: the_pages_of_another_company_stay_there"),
    ),
    (
        "GET",
        "/waiting-list/{departure}",
        Public("trips on the site: a_waiting_list_opens_only_for_what_the_site_shows"),
    ),
    (
        "POST",
        "/waiting-list/{departure}",
        Public("trips on the site: a_waiting_list_opens_only_for_what_the_site_shows"),
    ),
    (
        "GET",
        "/practice-payment/{reference}",
        Public("not on the live server: nobody_can_only_pretend_to_pay_on_the_live_server"),
    ),
    (
        "POST",
        "/practice-payment/{reference}",
        Public("not on the live server: nobody_can_only_pretend_to_pay_on_the_live_server"),
    ),
    ("GET", "/news", Public("the form")),
    (
        "POST",
        "/news",
        Public("asks an address for this company only: nobody_gets_news_without_having_said_yes"),
    ),
    ("GET", "/private-trips", Public("the form")),
    ("GET", "/boats", Public("the company's boats that groups can book")),
    ("GET", "/boats/{slug}", Public("one of those boats, with its free days")),
    ("GET", "/boats/{slug}/book", Public("the form for booking a boat")),
    ("GET", "/registration", Public("the company's papers, for everyone")),
    ("GET", "/gift-vouchers", Public("where people buy a gift voucher")),
    ("POST", "/gift-vouchers", Public("where people buy a gift voucher")),
    (
        "POST",
        "/gift-vouchers/balance",
        Public("tells only whoever has the code: whoever_has_the_code_sees_what_is_left"),
    ),
    ("GET", "/vans", Public("the company's rides that guests can book")),
    (
        "GET",
        "/vans/{slug}",
        Public("one of those rides, with its free days and times"),
    ),
    ("GET", "/vans/{slug}/book", Public("the short form for booking a ride")),
    (
        "POST",
        "/vans/{slug}/book",
        Public("limited per connection and per address, and the van is locked: a_van_is_never_given_twice"),
    ),
    (
        "POST",
        "/boats/{slug}/book",
        Public("limited per connection and per address, and the database allows one group per boat and day"),
    ),
    (
        "POST",
        "/private-trips",
        Public("writes to this company: a_private_trip_starts_as_a_message"),
    ),
    (
        "GET",
        "/reviews",
        Public("reviews on the site: reviews_stay_with_their_own_company"),
    ),
    (
        "GET",
        "{company}.tourkada.test/reviews/{id}",
        Public("signed link: a_review_needs_the_link_of_a_guest_who_travelled"),
    ),
    (
        "POST",
        "{company}.tourkada.test/reviews/{id}",
        Public("signed link: a_review_needs_the_link_of_a_guest_who_travelled"),
    ),
    (
        "DELETE",
        "{company}.tourkada.test/reviews/{id}",
        Public("signed link: a_review_needs_the_link_of_a_guest_who_travelled"),
    ),
    (
        "GET",
        "{company}.tourkada.test/my-ticket/{id}",
        Public("signed link: a_ticket_needs_its_link_and_a_confirmed_seat"),
    ),
    (
        "GET",
        "{company}.tourkada.test/my-news/{id}",
        Public("signed link: nobody_gets_news_without_having_said_yes"),
    ),
    (
        "POST",
        "{company}.tourkada.test/my-news/{id}",
        Public("signed link: nobody_gets_news_without_having_said_yes"),
    ),
    (
        "DELETE",
        "{company}.tourkada.test/my-news/{id}",
        Public("signed link: one_press_stops_the_news"),
    ),
    (
        "POST",
        "{company}.tourkada.test/news-stops/{id}",
        Public("signed link: one_press_stops_the_news"),
    ),
    (
        "GET",
        "{company}.tourkada.test/my-receipt/{id}",
        Public("signed link: a_receipt_shows_what_was_booked_and_paid"),
    ),
    (
        "GET",
        "{company}.tourkada.test/my-payment/{id}",
        Public("signed link: a_guest_shows_that_they_paid_and_the_office_confirms_the_seats"),
    ),
    (
        "POST",
        "{company}.tourkada.test/my-payment/{id}",
        Public("signed link: a_guest_shows_that_they_paid_and_the_office_confirms_the_seats"),
    ),
    (
        "POST",
        "{company}.tourkada.test/my-payment/{id}/online",
        Public("signed link: a_guest_pays_online_and_has_their_seat_at_once"),
    ),
    (
        "GET",
        "{company}.tourkada.test/my-payment/{id}/online/{reference}",
        Public("signed link: a_guest_pays_online_and_has_their_seat_at_once"),
    ),
    (
        "POST",
        "{company}.tourkada.test/my-payment/{id}/voucher",
        Public("signed link: a_voucher_pays_for_a_booking_and_keeps_the_rest"),
    ),
    (
        "GET",
        "{company}.tourkada.test/my-gift-voucher/{id}",
        Public("signed link: someone_buys_a_voucher_by_transfer"),
    ),
    (
        "POST",
        "{company}.tourkada.test/my-gift-voucher/{id}",
        Public("signed link: someone_buys_a_voucher_by_transfer"),
    ),
    (
        "POST",
        "{company}.tourkada.test/my-gift-voucher/{id}/online",
        Public("signed link: someone_buys_a_voucher_online"),
    ),
    (
        "GET",
        "{company}.tourkada.test/my-gift-voucher/{id}/online/{reference}",
        Public("signed link: someone_buys_a_voucher_online"),
    ),
    (
        "GET",
        "{company}.tourkada.test/my-waiver/{id}",
        Public("signed link: guests_sign_with_the_link_and_the_lists_show_who_has_not"),
    ),
    (
        "POST",
        "{company}.tourkada.test/my-waiver/{id}",
        Public("signed link: guests_sign_with_the_link_and_the_lists_show_who_has_not"),
    ),
    (
        "GET",
        "{company}.tourkada.test/my-ticket/{id}/calendar",
        Public("signed link: a_ticket_needs_its_link_and_a_confirmed_seat"),
    ),
    (
        "GET",
        "/tickets/{reference}",
        Public("shows nothing: the_code_on_a_ticket_opens_the_right_page_for_everyone"),
    ),
    (
        "GET",
        "/blog",
        Public("posts on the site: the_blog_shows_only_its_own_company"),
    ),
    (
        "GET",
        "/blog/{slug}",
        Public("one post on the site: the_blog_shows_only_its_own_company"),
    ),
    (
        "GET",
        "/tours/{slug}",
        Public("one published trip: the_site_shows_only_its_own_company"),
    ),
    (
        "GET",
        "/places/{slug}",
        Public("a place and its published trips: a_place_shows_only_its_own_company"),
    ),
    (
        "GET",
        "/destinations",
        Public("where published trips go: destinations_show_only_their_own_company"),
    ),
    (
        "GET",
        "/countries/{slug}",
        Public("a country and its published trips: destinations_show_only_their_own_company"),
    ),
    (
        "GET",
        "/book/{departure}",
        Public("a date on sale: the_site_shows_only_its_own_company"),
    ),
    (
        "POST",
        "/book/{departure}",
        Public("holds seats at this company: the_site_shows_only_its_own_company"),
    ),
    (
        "GET",
        "/booked",
        Public("the booking this browser just made: a_booking_can_be_seen_again_but_never_by_someone_else"),
    ),
    (
        "GET",
        "/my-booking",
        Public("needs a reference and a last name: a_booking_opens_with_its_reference_and_a_last_name"),
    ),
    (
        "POST",
        "/my-booking",
        Public("finds only this company's bookings: another_companys_booking_is_never_found"),
    ),
    ("DELETE", "/my-booking", Public("forgets the booking in this browser")),
    (
        "POST",
        "/my-booking/code",
        Public("emails only the lead guest: a_code_from_the_lead_guests_email_opens_everything"),
    ),
    (
        "PUT",
        "/my-booking/code",
        Public("checks the code: a_code_stops_working"),
    ),
    (
        "PUT",
        "/my-booking",
        Public("needs a code: everything_else_needs_a_code"),
    ),
    (
        "GET",
        "/my-booking/guests/create",
        Public("needs a code: everything_else_needs_a_code"),
    ),
    (
        "POST",
        "/my-booking/guests",
        Public("needs a code: everything_else_needs_a_code"),
    ),
    (
        "GET",
        "/my-booking/guests/{guest}/edit",
        Public("needs a code: everything_else_needs_a_code"),
    ),
    (
        "PUT",
        "/my-booking/guests/{guest}",
        Public("needs a code: everything_else_needs_a_code"),
    ),
    (
        "PUT",
        "/my-booking/invoice-details",
        Public("needs a code: everything_else_needs_a_code"),
    ),
    (
        "DELETE",
        "/my-booking/invoice-details",
        Public("needs a code: everything_else_needs_a_code"),
    ),
    (
        "GET",
        "/my-booking/move/create",
        Public("needs a code: everything_else_needs_a_code"),
    ),
    (
        "POST",
        "/my-booking/move",
        Public("needs a code: everything_else_needs_a_code"),
    ),
    (
        "DELETE",
        "/my-booking/move",
        Public("needs a code: everything_else_needs_a_code"),
    ),
    (
        "GET",
        "/my-booking/cancellation/create",
        Public("needs a code: everything_else_needs_a_code"),
    ),
    (
        "POST",
        "/my-booking/cancellation",
        Public("needs a code: everything_else_needs_a_code"),
    ),
    (
        "DELETE",
        "/my-booking/cancellation",
        Public("needs a code: everything_else_needs_a_code"),
    ),
    ("GET", "/portal", SignedIn),
    ("POST", "/logout", SignedIn),
    ("GET", "/help", SignedIn),
    ("GET", "/help/{topic}", SignedIn),
    ("GET", "/account", OwnAccount),
    ("PUT", "/account", OwnAccount),
    ("PUT", "/account/password", OwnAccount),
    ("GET", "/account/two-step", OwnAccount),
    ("POST", "/account/two-step", OwnAccount),
    ("DELETE", "/account/two-step", OwnAccount),
    ("POST", "/account/recovery-codes", OwnAccount),
    ("GET", "/agent/bookings", Agent),
    ("GET", "/agent/referrals", Agent),
    ("GET", "/agent/bookings/create", Agent),
    ("GET", "/agent/departures/{departure}/bookings/create", Agent),
    ("POST", "/agent/departures/{departure}/bookings", Agent),
    // Another agent of the same company gets a 404 too: an_agent_reaches_only_their_own_bookings...
    ("GET", "/agent/bookings/{booking}", Agent),
    ("PUT", "/agent/bookings/{booking}", Agent),
    ("POST", "/agent/bookings/{booking}/cancellation", Agent),
    ("POST", "/agent/bookings/{booking}/cancellation-request", Agent),
    ("DELETE", "/agent/bookings/{booking}/cancellation-request", Agent),
    ("POST", "/agent/bookings/{booking}/discount-requests", Agent),
    ("GET", "/agent/bookings/{booking}/guests/create", Agent),
    ("POST", "/agent/bookings/{booking}/guests", Agent),
    ("GET", "/agent/bookings/{booking}/guests/{guest}/edit", Agent),
    ("PUT", "/agent/bookings/{booking}/guests/{guest}", Agent),
    ("GET", "/departures", Manager),
    ("GET", "/departures/calendar", Manager),
    ("GET", "/departures/create", Manager),
    ("POST", "/departures", Manager),
    ("GET", "/departures/{departure}/edit", Manager),
    ("PUT", "/departures/{departure}", Manager),
    ("DELETE", "/departures/{departure}", Manager),
    ("POST", "/departures/{departure}/publication", Manager),
    ("POST", "/departures/{departure}/confirmation", Manager),
    ("POST", "/departures/{departure}/completion", Manager),
    ("POST", "/departures/{departure}/cancellation", Manager),
    ("PUT", "/departures/{departure}/staff", Manager),
    ("GET", "/reports", Manager),
    ("GET", "/reports/export", Manager),
    ("GET", "/reports/money", Manager),
    ("GET", "/reports/money/export", Manager),
    ("GET", "/departures/{departure}/guests", Manager),
    ("GET", "/departures/{departure}/guests/export", Manager),
    ("GET", "/departures/{departure}/bookings/create", Manager),
    ("POST", "/departures/{departure}/bookings", Manager),
    ("GET", "/bookings", Manager),
    ("GET", "/bookings/create", Manager),
    ("GET", "/bookings/{booking}", Manager),
    ("PUT", "/bookings/{booking}", Manager),
    ("POST", "/bookings/{booking}/confirmation", Manager),
    ("POST", "/bookings/{booking}/confirmation-email", Manager),
    ("PUT", "/bookings/{booking}/hold", Manager),
    ("GET", "/payments", Manager),
    ("GET", "/payments/online", Manager),
    ("POST", "/payments/online", Manager),
    ("GET", "/payments/disputes/{payment_dispute}", Manager),
    ("POST", "/online-payments/{online_payment}/refund", Manager),
    ("POST", "/online-payments/{online_payment}/exemption", Manager),
    ("GET", "/payments/{payment}/proof", Manager),
    ("POST", "/payments/{payment}/acceptance", Manager),
    ("POST", "/payments/{payment}/refusal", Manager),
    ("POST", "/bookings/{booking}/payments", Manager),
    ("POST", "/bookings/{booking}/refunds", Manager),
    ("POST", "/bookings/{booking}/online-refunds", Manager),
    ("POST", "/bookings/{booking}/voucher-payments", Manager),
    ("POST", "/bookings/{booking}/voucher-refunds", Manager),
    ("GET", "/invoices", Manager),
    ("GET", "/invoices/export", Manager),
    ("DELETE", "/invoices/{invoice}", Manager),
    ("POST", "/bookings/{booking}/invoices", Manager),
    ("PUT", "/bookings/{booking}/invoice-details", Manager),
    ("DELETE", "/bookings/{booking}/invoice-details", Manager),
    ("POST", "/bookings/{booking}/invoice-exemption", Manager),
    ("DELETE", "/bookings/{booking}/invoice-exemption", Manager),
    ("GET", "/vouchers", Manager),
    ("GET", "/vouchers/create", Manager),
    ("POST", "/vouchers", Manager),
    ("POST", "/vouchers/lookup", Manager),
    ("GET", "/vouchers/{gift_voucher}", Manager),
    ("GET", "/vouchers/{gift_voucher}/proof", Manager),
    ("POST", "/vouchers/{gift_voucher}/acceptance", Manager),
    ("POST", "/vouchers/{gift_voucher}/refusal", Manager),
    ("POST", "/vouchers/{gift_voucher}/email", Manager),
    ("POST", "/vouchers/{gift_voucher}/return", Manager),
    ("GET", "/settings/payments", Admin),
    ("PUT", "/settings/payments/refund-limit", Admin),
    ("PUT", "/settings/payments", Admin),
    ("GET", "/settings/tax", Admin),
    ("PUT", "/settings/tax", Admin),
    ("POST", "/settings/tax/certificate", Admin),
    ("DELETE", "/settings/tax/certificate", Admin),
    ("GET", "/settings/email", Admin),
    ("POST", "/settings/email", Admin),
    ("PUT", "/settings/email", Admin),
    ("DELETE", "/settings/email", Admin),
    ("POST", "/settings/email/tests", Admin),
    ("GET", "/settings/payments/online", Admin),
    ("POST", "/settings/payments/online", Admin),
    ("DELETE", "/settings/payments/online", Admin),
    ("POST", "/settings/payments/online/tries", Admin),
    ("GET", "/settings/payments/online/tries/{reference}", Admin),
    ("POST", "/settings/payments/ways", Admin),
    ("GET", "/settings/payments/ways/{payment_way}", Admin),
    ("POST", "/settings/payments/ways/{payment_way}", Admin),
    ("POST", "/settings/payments/ways/{payment_way}/retirement", Admin),
    ("DELETE", "/settings/payments/ways/{payment_way}/retirement", Admin),
    ("GET", "/emails", Manager),
    ("POST", "/emails/{guest_email}/retry", Manager),
    ("GET", "/departures/{departure}/date-change", Manager),
    ("POST", "/departures/{departure}/date-change", Manager),
    ("DELETE", "/departures/{departure}/date-change", Manager),
    ("PUT", "/date-change-answers/{date_change_answer}", Manager),
    ("GET", "/departures/{departure}/emails", Manager),
    ("POST", "/departures/{departure}/confirmation-emails", Manager),
    ("POST", "/departures/{departure}/messages", Manager),
    ("POST", "/bookings/{booking}/cancellation", Manager),
    ("GET", "/bookings/{booking}/guests/create", Manager),
    ("POST", "/bookings/{booking}/guests", Manager),
    ("GET", "/bookings/{booking}/guests/{guest}/edit", Manager),
    ("PUT", "/bookings/{booking}/guests/{guest}", Manager),
    ("POST", "/bookings/{booking}/guests/{guest}/cancellation", Manager),
    ("PUT", "/bookings/{booking}/guests/{guest}/lead", Manager),
    ("PUT", "/bookings/{booking}/guests/{guest}/extras", Manager),
    // Field staff open these too, but only for trips they run: field_staff_see_only_the_trips_they_run and
    // only_the_guides_of_a_trip_and_the_office_read_its_reports...
    ("GET", "/departures/{departure}/check-in", Manager),
    ("GET", "/departures/{departure}/passengers", Manager),
    ("PUT", "/guests/{guest}/check-in", Manager),
    ("POST", "/bookings/{booking}/cash", Manager),
    ("POST", "/bookings/{booking}/balance-exception", Manager),
    ("GET", "/departures/{departure}/reports", Manager),
    ("POST", "/departures/{departure}/reports", Manager),
    ("GET", "/trip-reports/{trip_report}/photo", Manager),
    ("GET", "/ticket-checks", CompanyStaff),
    ("POST", "/guests/{guest}/no-show-override", Manager),
    (
        "POST",
        "/cancellation-requests/{cancellation_request}/acceptance",
        Manager,
    ),
    (
        "POST",
        "/cancellation-requests/{cancellation_request}/dismissal",
        Manager,
    ),
    ("POST", "/move-requests/{move_request}/approval", Manager),
    ("POST", "/move-requests/{move_request}/refusal", Manager),
    ("POST", "/discount-requests/{discount_request}/approval", Manager),
    ("POST", "/discount-requests/{discount_request}/refusal", Manager),
    ("GET", "/affiliate-codes", Manager),
    ("GET", "/affiliate-codes/create", Manager),
    ("POST", "/affiliate-codes", Manager),
    ("GET", "/affiliate-codes/{affiliate_code}/edit", Manager),
    ("PUT", "/affiliate-codes/{affiliate_code}", Manager),
    ("DELETE", "/affiliate-codes/{affiliate_code}", Manager),
    ("GET", "/schedules", Manager),
    ("GET", "/schedules/create", Manager),
    ("POST", "/schedules", Manager),
    ("GET", "/schedules/{departure_schedule}/edit", Manager),
    ("PUT", "/schedules/{departure_schedule}", Manager),
    ("DELETE", "/schedules/{departure_schedule}", Manager),
    ("GET", "/cancelled-days/create", Manager),
    ("POST", "/cancelled-days", Manager),
    ("GET", "/blackout-dates", Manager),
    ("POST", "/blackout-dates", Manager),
    ("DELETE", "/blackout-dates/{blackout_date}", Manager),
    ("GET", "/customers", Manager),
    ("GET", "/customers/{guest}", Manager),
    ("GET", "/vehicles", Manager),
    ("POST", "/vehicles", Manager),
    ("GET", "/vehicles/{vehicle}/edit", Manager),
    ("PUT", "/vehicles/{vehicle}", Manager),
    ("POST", "/vehicles/{vehicle}/retirement", Manager),
    ("DELETE", "/vehicles/{vehicle}/retirement", Manager),
    ("PUT", "/departures/{departure}/vehicles", Manager),
    ("GET", "/vehicles/{vehicle}/offer", Manager),
    ("PUT", "/vehicles/{vehicle}/offer", Manager),
    ("GET", "/vehicles/{vehicle}/days", Manager),
    ("POST", "/vehicles/{vehicle}/departures", Manager),
    ("PUT", "/departures/{departure}/boat-day", Manager),
    ("POST", "/vehicles/{vehicle}/closures", Manager),
    ("DELETE", "/boat-closures/{boat_closure}", Manager),
    ("POST", "/vehicles/{vehicle}/photos", Manager),
    ("PUT", "/boat-photos/{boat_photo}", Manager),
    ("DELETE", "/boat-photos/{boat_photo}", Manager),
    ("PUT", "/boat-photos/{boat_photo}/position", Manager),
    ("GET", "/rides", Manager),
    ("GET", "/rides/create", Manager),
    ("POST", "/rides", Manager),
    ("GET", "/rides/{ride}/edit", Manager),
    ("PUT", "/rides/{ride}", Manager),
    ("DELETE", "/rides/{ride}", Manager),
    ("GET", "/ride-bookings/create", Manager),
    ("POST", "/ride-bookings", Manager),
    ("PUT", "/departures/{departure}/ride-time", Manager),
    ("PUT", "/departures/{departure}/ride-van", Manager),
    ("PUT", "/departures/{departure}/group-chat", Manager),
    ("GET", "/departures/{departure}/rooms", Manager),
    ("POST", "/departures/{departure}/rooms", Manager),
    ("GET", "/departures/{departure}/rooms/export", Manager),
    ("DELETE", "/departures/{departure}/rooms/{room}", Manager),
    ("PUT", "/departures/{departure}/room-guests", Manager),
    ("GET", "/newsletters", Manager),
    ("GET", "/newsletters/create", Manager),
    ("POST", "/newsletters", Manager),
    ("GET", "/newsletters/{newsletter}/edit", Manager),
    ("PUT", "/newsletters/{newsletter}", Manager),
    ("DELETE", "/newsletters/{newsletter}", Manager),
    ("POST", "/newsletters/{newsletter}/test", Manager),
    ("POST", "/newsletters/{newsletter}/sending", Manager),
    ("GET", "/departures/{departure}/costs", Manager),
    ("PUT", "/departures/{departure}/costs", Manager),
    ("POST", "/trip-reports/{trip_report}/resolution", Manager),
    ("DELETE", "/trip-reports/{trip_report}", Manager),
    ("GET", "/packages", Manager),
    ("GET", "/packages/create", Manager),
    ("POST", "/packages", Manager),
    ("GET", "/packages/{tour_package}/edit", Manager),
    ("PUT", "/packages/{tour_package}", Manager),
    ("POST", "/packages/{tour_package}/copies", Manager),
    ("POST", "/packages/{tour_package}/publication", Manager),
    ("DELETE", "/packages/{tour_package}/publication", Manager),
    ("POST", "/packages/{tour_package}/archive", Manager),
    ("DELETE", "/packages/{tour_package}/archive", Manager),
    ("POST", "/packages/{tour_package}/photos", Manager),
    ("PUT", "/package-photos/{package_photo}", Manager),
    ("DELETE", "/package-photos/{package_photo}", Manager),
    ("PUT", "/package-photos/{package_photo}/position", Manager),
    ("GET", "/messages", Manager),
    ("GET", "/messages/{conversation}", Manager),
    ("POST", "/messages/{conversation}/answers", Manager),
    ("POST", "/messages/{conversation}/notes", Manager),
    ("PUT", "/messages/{conversation}/assignment", Manager),
    ("POST", "/messages/{conversation}/resolution", Manager),
    ("DELETE", "/messages/{conversation}/resolution", Manager),
    ("POST", "/answers/{conversation_message}/retry", Manager),
    ("DELETE", "/waiting-list-entries/{waiting_list_entry}", Manager),
    ("GET", "/guest-reviews", Manager),
    ("PUT", "/guest-reviews/{review}", Manager),
    ("POST", "/guest-reviews/{review}/hiding", Manager),
    ("DELETE", "/guest-reviews/{review}/hiding", Manager),
    ("GET", "/posts", Manager),
    ("GET", "/posts/create", Manager),
    ("POST", "/posts", Manager),
    ("GET", "/posts/{post}/edit", Manager),
    ("PUT", "/posts/{post}", Manager),
    ("DELETE", "/posts/{post}", Manager),
    ("POST", "/posts/{post}/publication", Manager),
    ("DELETE", "/posts/{post}/publication", Manager),
    ("POST", "/posts/{post}/cover", Manager),
    ("DELETE", "/posts/{post}/cover", Manager),
    ("GET", "/staff", StaffManager),
    ("GET", "/staff/create", StaffManager),
    ("POST", "/staff", StaffManager),
    ("GET", "/staff/{user}/edit", StaffManager),
    ("PUT", "/staff/{user}", StaffManager),
    ("DELETE", "/staff/{user}", StaffManager),
    ("POST", "/staff/{user}/suspension", StaffManager),
    ("DELETE", "/staff/{user}/suspension", StaffManager),
    ("POST", "/staff/{user}/invitation", StaffManager),
    ("POST", "/staff/{user}/password-reset", StaffManager),
    ("DELETE", "/staff/{user}/sessions", StaffManager),
    ("DELETE", "/staff/{user}/two-step", StaffManager),
    ("GET", "/setup", Admin),
    ("GET", "/settings", Admin),
    ("GET", "/settings/company", Admin),
    ("PUT", "/settings/company", Admin),
    ("GET", "/settings/terms", Admin),
    ("PUT", "/settings/terms", Admin),
    ("GET", "/settings/site/features", Admin),
    ("PUT", "/settings/site/features", Admin),
    ("PUT", "/settings/guest-details", Admin),
    ("POST", "/settings/logo", Admin),
    ("DELETE", "/settings/logo", Admin),
    ("GET", "/settings/support", Admin),
    ("POST", "/settings/support", Admin),
    ("DELETE", "/settings/support", Admin),
    ("GET", "/settings/site", Admin),
    ("PUT", "/settings/site", Admin),
    ("POST", "/settings/site/photo", Admin),
    ("DELETE", "/settings/site/photo", Admin),
    ("GET", "/settings/site/first-page", Admin),
    ("POST", "/settings/site/first-page", Admin),
    ("GET", "/settings/site/look", Admin),
    ("PUT", "/settings/site/look", Admin),
    ("GET", "/settings/site/places", Admin),
    ("PUT", "/settings/site/places", Admin),
    ("GET", "/settings/site/places/{slug}/edit", Admin),
    ("PUT", "/settings/site/places/{slug}", Admin),
    ("GET", "/settings/guest-details", Admin),
    ("DELETE", "/settings/guest-details", Admin),
    ("GET", "/settings/guest-details/download", Admin),
    ("GET", "/settings/button", Admin),
    ("GET", "/settings/import", Admin),
    ("POST", "/settings/import", Admin),
    ("GET", "/settings/export", Admin),
    ("POST", "/settings/export", Admin),
    (
        "GET",
        "{company}.tourkada.test/settings/export/download",
        Public("Needs an Admin and a signed link: the_link_is_only_for_an_admin_of_that_company_and_expires"),
    ),
    ("GET", "/audit-log", Auditor),
    ("GET", "/demonstrations", Platform),
    ("DELETE", "/demonstrations/{demonstration_request}", Platform),
    ("GET", "/notices", Platform),
    ("POST", "/notices", Platform),
    ("DELETE", "/notices/{notice}", Platform),
    ("GET", "/companies", Platform),
    ("GET", "/companies/create", Platform),
    ("POST", "/companies", Platform),
    ("GET", "/companies/{company}", Platform),
    ("POST", "/companies/{company}/admins", Platform),
    ("POST", "/companies/{company}/support-visits", Platform),
    ("POST", "/companies/{company}/suspension", Platform),
    ("DELETE", "/companies/{company}/suspension", Platform),
    ("POST", "/companies/{company}/closure", Platform),
    ("DELETE", "/companies/{company}/closure", Platform),
];

/// Someone to sign in as, the site they use and the routes they may open.
struct Person {
    user: User,
    site: &'static str,
    allowed: &'static [Access],
}

async fn person(role: Role) -> laravel::Result<Person> {
    let (user, site, allowed): (_, _, &[Access]) = match role {
        Role::Admin => (
            User::factory().admin(),
            "",
            &[
                SignedIn,
                OwnAccount,
                CompanyStaff,
                Manager,
                Admin,
                StaffManager,
                Auditor,
            ],
        ),
        Role::Manager => (User::factory(), "", &[SignedIn, OwnAccount, CompanyStaff, Manager]),
        Role::Support => (User::factory().support(), "", &[SignedIn, CompanyStaff, Manager]),
        Role::FieldStaff => (User::factory().field_staff(), "", &[SignedIn, OwnAccount, CompanyStaff]),
        Role::Agent => (User::factory().agent(), "", &[SignedIn, OwnAccount, Agent]),
        Role::PlatformAdmin => (
            User::factory().platform_admin(),
            PLATFORM,
            &[SignedIn, OwnAccount, StaffManager, Auditor, Platform],
        ),
    };
    let user = match role {
        Role::PlatformAdmin => tenancy::within(Tenant::Platform, async || user.create().await).await?,
        _ => user.create().await?,
    };

    Ok(Person { user, site, allowed })
}

/// Every route that needs someone to sign in.
fn private_routes() -> impl Iterator<Item = (&'static str, &'static str, Access)> {
    ROUTES
        .iter()
        .copied()
        .filter(|(_, _, access)| !matches!(access, Public(_)))
}

/// Records whose IDs a route can take.
struct Records<'a> {
    company: &'a Company,
    user: &'a User,
    package: &'a TourPackage,
    photo: &'a PackagePhoto,
    post: &'a Post,
    place: &'a PlaceText,
    departure: &'a Departure,
    schedule: &'a DepartureSchedule,
    blackout: &'a BlackoutDate,
    vehicle: &'a Vehicle,
    boat_photo: &'a BoatPhoto,
    boat_closure: &'a BoatClosure,
    ride: &'a Ride,
    report: &'a TripReport,
    newsletter: &'a Newsletter,
    room: &'a Room,
    booking: &'a Booking,
    guest: &'a Guest,
    code: &'a AffiliateCode,
    discount_request: &'a DiscountRequest,
    cancellation_request: &'a CancellationRequest,
    move_request: &'a MoveRequest,
    email: &'a GuestEmail,
    conversation: &'a Conversation,
    answer: &'a ConversationMessage,
    date_change_answer: &'a DateChangeAnswer,
    review: &'a Review,
    waiting: &'a WaitingListEntry,
    payment: &'a Payment,
    payment_way: &'a PaymentWay,
    gift_voucher: &'a GiftVoucher,
    invoice: &'a Invoice,
    online_payment: &'a OnlinePayment,
    payment_dispute: &'a PaymentDispute,
    notice: u64,
}

/// Put the IDs into a route's address.
fn fill(uri: &str, records: Records) -> String {
    let filled = uri
        .replace("{topic}", "account")
        .replace("{demonstration_request}", "0")
        .replace("{notice}", &records.notice.to_string())
        .replace("{company}", &records.company.id.to_string())
        .replace("{user}", &records.user.id.to_string())
        .replace("{tour_package}", &records.package.id.to_string())
        .replace("{package_photo}", &records.photo.id.to_string())
        .replace("{review}", &records.review.id.to_string())
        .replace("{waiting_list_entry}", &records.waiting.id.to_string())
        .replace("{reference}", &records.online_payment.reference)
        .replace("{online_payment}", &records.online_payment.id.to_string())
        .replace("{payment_dispute}", &records.payment_dispute.id.to_string())
        .replace("{payment}", &records.payment.id.to_string())
        .replace("{payment_way}", &records.payment_way.id.to_string())
        .replace("{invoice}", &records.invoice.id.to_string())
        .replace("{gift_voucher}", &records.gift_voucher.id.to_string())
        .replace("{post}", &records.post.id.to_string())
        .replace("{slug}", &records.place.slug)
        .replace("{departure}", &records.departure.id.to_string())
        .replace("{departure_schedule}", &records.schedule.id.to_string())
        .replace("{blackout_date}", &records.blackout.id.to_string())
        .replace("{newsletter}", &records.newsletter.id.to_string())
        .replace("{trip_report}", &records.report.id.to_string())
        .replace("{vehicle}", &records.vehicle.id.to_string())
        .replace("{boat_photo}", &records.boat_photo.id.to_string())
        .replace("{boat_closure}", &records.boat_closure.id.to_string())
        .replace("{ride}", &records.ride.id.to_string())
        .replace("{room}", &records.room.id.to_string())
        .replace("{booking}", &records.booking.id.to_string())
        .replace("{guest}", &records.guest.id.to_string())
        .replace("{guest_email}", &records.email.id.to_string())
        .replace("{conversation}", &records.conversation.id.to_string())
        .replace("{conversation_message}", &records.answer.id.to_string())
        .replace("{date_change_answer}", &records.date_change_answer.id.to_string())
        .replace("{affiliate_code}", &records.code.id.to_string())
        .replace("{cancellation_request}", &records.cancellation_request.id.to_string())
        .replace("{move_request}", &records.move_request.id.to_string())
        .replace("{discount_request}", &records.discount_request.id.to_string());
    assert!(
        !filled.contains('{'),
        "{uri} takes a new kind of ID: add it to `Records`"
    );

    filled
}

/// Fill in records nobody has touched yet, since the request before may have changed or deleted the last ones.
/// `person` is who asks, because an agent finds only bookings of their own.
async fn fill_with_new_records(method: &str, uri: &str, person: Option<&User>) -> laravel::Result<String> {
    let package = TourPackage::factory().create().await?;
    // Agents find only departures that are on sale, while a draft is the only kind a Manager can delete...
    let status = if uri.starts_with("/agent") {
        DepartureStatus::Scheduled
    } else {
        DepartureStatus::Draft
    };
    let departure = Departure::factory()
        .status(status)
        .for_(Departure::tour_package, &package)
        .create()
        .await?;
    let booking = create!(Booking::factory() {
        departure: &departure,
        agent_id: person.map(|user| user.id),
    })
    .await?;

    let blank = Departure::factory()
        .status(status)
        .for_(Departure::tour_package, &package)
        .create()
        .await?;

    let online_payment = OnlinePayment::factory()
        .for_(OnlinePayment::payment_account, PaymentAccount::factory().retired())
        .create()
        .await?;

    Ok(fill(
        uri,
        Records {
            company: &Company::factory().create().await?,
            user: &User::factory().create().await?,
            departure: &blank,
            schedule: &DepartureSchedule::factory()
                .for_(DepartureSchedule::tour_package, &package)
                .create()
                .await?,
            post: &Post::factory().create().await?,
            place: &PlaceText::factory().create().await?,
            blackout: &BlackoutDate::factory().create().await?,
            vehicle: &Vehicle::factory().offered().create().await?,
            boat_photo: &BoatPhoto::factory().create().await?,
            boat_closure: &BoatClosure::factory().create().await?,
            ride: &Ride::factory().create().await?,
            newsletter: &Newsletter::factory().create().await?,
            report: &create!(TripReport::factory() {
            departure: &blank,
            photo: Json(ReportPhoto { name: "railing".to_owned(), width: 480 }),
            })
            .await?,
            room: &create!(Room::factory() { departure: &blank }).await?,
            guest: &Guest::factory().lead().for_(Guest::booking, &booking).create().await?,
            code: &AffiliateCode::factory().create().await?,
            cancellation_request: &CancellationRequest::factory()
                .for_(CancellationRequest::booking, &booking)
                .create()
                .await?,
            discount_request: &DiscountRequest::factory()
                .for_(DiscountRequest::booking, &booking)
                .create()
                .await?,
            move_request: &create!(MoveRequest::factory() { booking: &booking, departure: &departure }).await?,
            email: &create!(GuestEmail::factory().failed() { booking: &booking }).await?,
            // Only a resolved conversation can be reopened...
            conversation: &create!(Conversation::factory() {
                status: if uri.ends_with("/resolution") && method == "DELETE" {
                    ConversationStatus::Resolved
                } else {
                    ConversationStatus::Open
                },
                is_waiting: false,
            })
            .await?,
            answer: &ConversationMessage::factory().create().await?,
            date_change_answer: &create!(DateChangeAnswer::factory() {
                booking: &booking,
                date_change: DateChange::factory().for_(DateChange::departure, &departure).cancelled_trip(),
            })
            .await?,
            waiting: &WaitingListEntry::factory().create().await?,
            payment: &create!(Payment::factory() {
                booking: &booking,
                proof: Json(ReportPhoto { name: "receipt".to_owned(), width: 480 }),
            })
            .await?,
            payment_way: &PaymentWay::factory().create().await?,
            invoice: &create!(Invoice::factory() { booking: &booking }).await?,
            gift_voucher: &create!(GiftVoucher::factory() {
                proof: Json(ReportPhoto { name: "receipt".to_owned(), width: 480 }),
            })
            .await?,
            online_payment: &online_payment,
            payment_dispute: &create!(PaymentDispute::factory() {
                payment_account_id: online_payment.payment_account_id,
                online_payment: &online_payment,
            })
            .await?,
            notice: create!(Notice {
                body: "Back soon",
                shows_until: laravel::now().timestamp()
            })
            .await?
            .id,
            // Only a hidden review can be shown again...
            review: &create!(Review::factory() {
                booking: &booking,
                tour_package: &package,
                hidden_because: (method == "DELETE").then_some(HiddenBecause::Offensive),
            })
            .await?,
            booking: &booking,
            photo: &PackagePhoto::factory()
                .for_(PackagePhoto::tour_package, &package)
                .create()
                .await?,
            package: &package,
        },
    ))
}

async fn send(app: &Application, method: &str, url: &str, user: Option<&User>) -> TestResponse {
    let request = match method {
        "GET" => app.get(url),
        "POST" => app.post(url),
        "PUT" => app.put(url),
        "PATCH" => app.patch(url),
        "DELETE" => app.delete(url),
        _ => panic!("{method} isn't handled: add it to `send`"),
    };

    match user {
        Some(user) => request.acting_as(user).await,
        None => request.await,
    }
}

/// Everything the company has, in every table that holds companies' records.
async fn everything_of(company: &Company) -> laravel::Result<Vec<String>> {
    let tables = db::query!(
        "SELECT table_name::text AS name FROM information_schema.columns
         WHERE column_name = 'company_id' AND table_schema = current_schema() ORDER BY 1"
    )
    .select()
    .await?;
    let mut records = Vec::new();

    for (table, column) in tables
        .iter()
        .map(|row| Ok((row.try_get("name")?, "company_id")))
        .chain([Ok(("companies".to_owned(), "id"))])
        .collect::<laravel::Result<Vec<(String, &str)>>>()?
    {
        let select = format!(
            "SELECT '{table}: ' || t::text AS row FROM {table} t WHERE {column} = {} ORDER BY 1",
            company.id
        );
        let rows = db::transaction(async |tx| tx.query(db::AssertSqlSafe(select.clone())).select().await).await?;

        for row in &rows {
            records.push(row.try_get("row")?);
        }
    }

    Ok(records)
}

async fn neighbour_with_history() -> laravel::Result<Neighbour> {
    let other = isla_verde("isla-verde@example.com").await?;

    tenancy::within(Tenant::Company(other.company.id), async || {
        // The money report needs one on the day that the tests look at...
        create!(Payment::factory().accepted() {
            booking: &other.booking,
            paid_on: other.departure.departs_on,
        })
        .await?;

        audit::created(Some(&other.admin), AuditAction::PackageCreated, &other.package).await
    })
    .await?;

    Ok(other)
}

#[laravel::test]
fn every_route_is_listed(app: Application) {
    let registered: BTreeSet<_> = app
        .routes()
        .iter()
        .map(|route| {
            let methods: Vec<_> = route
                .methods
                .iter()
                .map(String::as_str)
                .filter(|m| *m != "HEAD")
                .collect();
            format!(
                "{} {}{}",
                methods.join("|"),
                route.domain.as_deref().unwrap_or(""),
                route.uri
            )
        })
        .collect();
    let listed: BTreeSet<_> = ROUTES
        .iter()
        .map(|(method, uri, _)| format!("{method} {uri}"))
        .collect();

    let missing: Vec<_> = registered.difference(&listed).collect();
    let gone: Vec<_> = listed.difference(&registered).collect();
    assert!(
        missing.is_empty(),
        "add these routes to ROUTES in tests/isolation.rs: {missing:#?}"
    );
    assert!(
        gone.is_empty(),
        "these routes no longer exist, so remove them from ROUTES: {gone:#?}"
    );
}

#[laravel::test]
async fn another_companys_ids_answer_404_and_change_nothing(app: Application) -> laravel::Result<()> {
    let _http = client::fake();
    let _mail = mail::fake();
    let _disk = storage::fake("local")?;
    let mut company = red_carabao().await?;
    update!(company {
        rents_boats: true,
        rents_vans: true
    })
    .await?;
    with_tax_details(&mut company).await?;
    storage::put(&format!("companies/{}/railing-480.jpg", company.id), "A photo").await?;
    storage::put(&format!("companies/{}/receipt-480.jpg", company.id), "A photo").await?;
    let ana = User::factory().admin().create().await?;
    let pia = User::factory().agent().create().await?;
    let other = Box::pin(neighbour_with_history()).await?;
    let before = everything_of(&other.company).await?;
    assert_eq!(before.len(), 52);

    for (method, uri, access) in private_routes() {
        // Help is the same at every company...
        if access == Platform || !uri.contains('{') || uri.contains("{topic}") {
            continue;
        }

        let theirs = fill(
            uri,
            Records {
                company: &other.company,
                user: &other.admin,
                package: &other.package,
                photo: &other.photo,
                post: &other.post,
                place: &other.place,
                departure: &other.departure,
                schedule: &other.schedule,
                blackout: &other.blackout,
                vehicle: &other.vehicle,
                boat_photo: &other.boat_photo,
                boat_closure: &other.boat_closure,
                ride: &other.ride,
                report: &other.report,
                newsletter: &other.newsletter,
                room: &other.room,
                booking: &other.booking,
                guest: &other.guest,
                code: &other.code,
                discount_request: &other.discount_request,
                cancellation_request: &other.cancellation_request,
                move_request: &other.move_request,
                email: &other.email,
                conversation: &other.conversation,
                answer: &other.answer,
                date_change_answer: &other.date_change_answer,
                review: &other.review,
                waiting: &other.waiting,
                payment: &other.payment,
                payment_way: &other.payment_way,
                gift_voucher: &other.gift_voucher,
                invoice: &other.invoice,
                online_payment: &other.online_payment,
                payment_dispute: &other.payment_dispute,
                // Only the Tourkada team opens an address with one...
                notice: 0,
            },
        );
        let person = if access == Agent { &pia } else { &ana };
        let response = send(&app, method, &theirs, Some(person)).await;
        assert_eq!(response.status(), 404, "{method} {uri} with another company's ID");

        // The same request works with our own ID, so the 404 is about whose record it is...
        let ours = Box::pin(fill_with_new_records(method, uri, Some(person))).await?;
        let response = send(&app, method, &ours, Some(person)).await;
        assert!(
            response.status().is_success() || response.status().is_redirection(),
            "{method} {uri} with our own ID: {}",
            response.status()
        );
    }

    assert_eq!(everything_of(&other.company).await?, before);

    Ok(())
}

#[laravel::test]
async fn no_page_shows_another_companys_records(app: Application) -> laravel::Result<()> {
    with_tax_details(&mut red_carabao().await?).await?;
    let ana = User::factory().admin().create().await?;
    let pia = User::factory().agent().create().await?;
    let other = Box::pin(neighbour_with_history()).await?;
    let day = other.departure.departs_on;

    for (method, uri, access) in private_routes() {
        if access == Platform || method != "GET" || uri.contains('{') {
            continue;
        }

        let (person, neighbour) = if access == Agent {
            (&pia, &other.agent)
        } else {
            (&ana, &other.admin)
        };

        // Search too: a badly joined filter can bring back what the plain list hides. Reports need the day of the
        // other company's departure, and pages without a period ignore it...
        let by_reference = format!("&search={}", other.booking.reference);
        let searches = if uri.starts_with("/settings/guest-details") {
            // Finds one person at a time, and nobody without their address or reference...
            vec![by_reference.as_str()]
        } else if uri == "/invoices" {
            vec!["", "&show=written"]
        } else {
            vec!["", "&search=Verde"]
        };

        for search in searches {
            let query = format!("?from={day}&to={day}{search}");
            let page = send(&app, method, &format!("{uri}{query}"), Some(person)).await;
            assert!(
                !page.text().contains("Isla Verde"),
                "{uri}{query} shows another company's records"
            );

            // Its own people see the name there, so the check above looks in the right place...
            let url = format!("http://isla-verde.tourkada.test{uri}{query}");
            let page = send(&app, method, &url, Some(neighbour)).await;
            assert!(
                page.status().is_redirection() || page.text().contains("Isla Verde"),
                "{url}"
            );
        }
    }

    Ok(())
}

/// A test of its own for each role, because one long test gets slower with every record it leaves behind.
macro_rules! each_role_opens_only_what_it_may {
    ($($name:ident: $role:expr,)*) => {$(
        #[laravel::test]
        async fn $name(app: Application) -> laravel::Result<()> {
            opens_only_what_it_may(app, $role).await
        }
    )*};
}

each_role_opens_only_what_it_may! {
    an_admin_opens_only_what_they_may: Role::Admin,
    a_manager_opens_only_what_they_may: Role::Manager,
    support_opens_only_what_it_may: Role::Support,
    field_staff_open_only_what_they_may: Role::FieldStaff,
    an_agent_opens_only_what_they_may: Role::Agent,
    the_platform_team_opens_only_what_it_may: Role::PlatformAdmin,
}

async fn opens_only_what_it_may(app: Application, role: Role) -> laravel::Result<()> {
    let _mail = mail::fake();
    let home = red_carabao().await?;
    let person = person(role).await?;

    for (method, uri, access) in private_routes() {
        let path = Box::pin(fill_with_new_records(
            method,
            uri,
            Some(&person.user).filter(|user| user.role == Role::Agent),
        ))
        .await?;
        let is_allowed = person.allowed.contains(&access);
        // Reading everything is slow, and matters only when nothing may change...
        let before = if is_allowed {
            Vec::new()
        } else {
            everything_of(&home).await?
        };
        let status = send(&app, method, &format!("{}{path}", person.site), Some(&person.user))
            .await
            .status();

        if is_allowed {
            assert_ne!(status, 403, "{role:?} may use {method} {uri}");
            // Someone who is stuck finds an answer about the page they are on...
            assert!(
                method != "GET" || uri.starts_with("/help") || help::about(uri, role).is_some(),
                "{role:?} finds no help about {uri}"
            );
        } else {
            assert_eq!(status, 403, "{role:?} may not use {method} {uri}");
            assert_eq!(everything_of(&home).await?, before, "{method} {uri} changed something");
        }
    }

    Ok(())
}

#[laravel::test]
async fn nothing_private_opens_without_signing_in(app: Application) -> laravel::Result<()> {
    red_carabao().await?;

    for (method, uri, _) in private_routes() {
        for site in ["http://red-carabao.tourkada.test", PLATFORM] {
            let path = Box::pin(fill_with_new_records(method, uri, None)).await?;
            let response = send(&app, method, &format!("{site}{path}"), None).await;
            let location = response.header("location").unwrap_or_default();

            assert!(
                response.status().is_redirection() && location.ends_with("/login"),
                "{method} {site}{uri} answered {} {location} to someone who isn't signed in",
                response.status()
            );
        }
    }

    Ok(())
}
