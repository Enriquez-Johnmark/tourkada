use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::TourPackage;
use crate::pictures;

#[model]
pub struct PackagePhoto {
    pub id: u64,
    pub tour_package_id: u64,
    /// The start of its file names. See `pictures::files`.
    pub name: String,
    pub width: i32,
    pub height: i32,
    /// What the photo shows, for people who can't see it.
    pub description: String,
    /// The first is the package's main photo.
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub tour_package: BelongsTo<TourPackage>,
}

impl PackagePhoto {
    pub fn files(&self) -> Vec<String> {
        pictures::files(&self.name, self.width)
    }
}

#[factory(PackagePhoto)]
pub struct PackagePhotoFactory;

impl PackagePhotoFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<PackagePhoto> {
        create!(PackagePhoto {
            tour_package: TourPackage::factory(),
            name: laravel::str::random(40),
            width: 1200,
            height: 800,
            description: "Chocolate Hills from the viewing deck",
            position: 0,
        })
    }
}
