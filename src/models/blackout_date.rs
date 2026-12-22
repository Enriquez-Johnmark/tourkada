use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};

/// Days when nothing runs, such as Holy Week.
#[model]
pub struct BlackoutDate {
    pub id: u64,
    pub starts_on: Date,
    pub ends_on: Date,
    pub reason: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl BlackoutDate {
    pub fn covers(&self, day: Date) -> bool {
        self.starts_on <= day && day <= self.ends_on
    }

    pub async fn covering(day: Date) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::starts_on.le(day) & Self::ends_on.ge(day))
            .first()
            .await
    }
}

#[factory(BlackoutDate)]
pub struct BlackoutDateFactory;

impl BlackoutDateFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<BlackoutDate> {
        let today = laravel::now().date();

        create!(BlackoutDate {
            starts_on: today + 7.days(),
            ends_on: today + 9.days(),
            reason: "Holy Week",
        })
    }
}
