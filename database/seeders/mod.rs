use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Role, TourPackage, User};

/// Sample data for local development only. Every account's password is "password".
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    laravel::abort_if(laravel::config().app.env.is_production(), 403)?;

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
}
