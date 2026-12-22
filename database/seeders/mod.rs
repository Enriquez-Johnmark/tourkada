use laravel::db::seeder;
use laravel::model::create;
use laravel::time::ToSpan;

use crate::models::{Company, Departure, DepartureStatus, Role, TourPackage, User};
use crate::philippine_time;
use crate::tenancy::{self, Tenant};

/// Sample data for local development only. Every account's password is "password".
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    laravel::abort_if(laravel::config().app.env.is_production(), 403)?;

    let (red_carabao, isla_verde) = tenancy::within(Tenant::Platform, async || {
        create!(User::factory().platform_admin() { name: "Olive Owner", email: "owner@example.com" }).await?;

        Ok((
            create!(Company::factory() { name: "Red Carabao", slug: "red-carabao", brand_color: "#9b2c1f" }).await?,
            create!(Company::factory() { name: "Isla Verde Tours", slug: "isla-verde" }).await?,
        ))
    })
    .await?;

    tenancy::within(Tenant::Company(red_carabao.id), async || {
        for (name, email, role) in [
            ("Ana Admin", "admin@example.com", Role::Admin),
            ("Marco Manager", "manager@example.com", Role::Manager),
            ("Fe Fieldstaff", "field@example.com", Role::FieldStaff),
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
        })
        .await?;

        let today = philippine_time::today()?;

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
        }

        Ok(())
    })
    .await?;

    // The same address as Red Carabao's Admin, to show that each company has its own accounts...
    tenancy::within(Tenant::Company(isla_verde.id), async || {
        create!(User::factory().admin() { name: "Ana Verde", email: "admin@example.com" }).await?;

        Ok(())
    })
    .await
}
