use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Company, Role, TourPackage, User};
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

        create!(TourPackage::factory() {
            title: "Bohol Countryside Day Tour",
            slug: "bohol-countryside-day-tour",
        })
        .await?;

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
