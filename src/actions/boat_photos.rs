use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::{atomically, audit, boats};
use crate::models::{AuditAction, BoatPhoto, User};
use crate::pictures::{self, Photo};

const MAX_PHOTOS: usize = 20;

pub async fn all(boat_id: u64) -> laravel::Result<Vec<BoatPhoto>> {
    BoatPhoto::query()
        .filter(BoatPhoto::vehicle_id.eq(boat_id))
        .order_by(BoatPhoto::position.asc())
        .order_by(BoatPhoto::id.asc())
        .get()
        .await
}

pub async fn add(actor: &User, boat_id: u64, photo: Photo, description: &str) -> laravel::Result<()> {
    atomically(async || {
        let boat = boats::lock(boat_id).await?;
        let count = all(boat.id).await?.len();

        if count >= MAX_PHOTOS {
            invalid!(photo => format!("A boat can have {MAX_PHOTOS} photos. Remove one first."));
        }

        create!(BoatPhoto {
            vehicle_id: boat.id,
            name: &photo.name,
            width: photo.width,
            height: photo.height,
            description: description,
            position: i32::try_from(count)?,
        })
        .await?;
        audit::changed(
            Some(actor),
            AuditAction::VehiclePhotoAdded,
            &boat,
            None,
            json!({ "photo": description }),
        )
        .await
    })
    .await
}

pub async fn describe(actor: &User, photo: &BoatPhoto, description: &str) -> laravel::Result<()> {
    atomically(async || {
        let boat = boats::lock(photo.vehicle_id).await?;
        let mut photo = BoatPhoto::find_or_fail(photo.id).await?;
        let before = photo.description.clone();

        if before == description {
            return Ok(());
        }

        update!(photo {
            description: description
        })
        .await?;
        audit::changed(
            Some(actor),
            AuditAction::VehicleUpdated,
            &boat,
            Some(json!({ "photo": before })),
            json!({ "photo": description }),
        )
        .await
    })
    .await
}

/// Put a photo in another place, and close the gap it leaves.
pub async fn move_to(actor: &User, photo: &BoatPhoto, position: usize) -> laravel::Result<()> {
    atomically(async || {
        let boat = boats::lock(photo.vehicle_id).await?;
        let mut photos = all(boat.id).await?;
        let from = photos.iter().position(|other| other.id == photo.id).or_abort(404)?;
        let to = position.min(photos.len() - 1);

        if from == to {
            return Ok(());
        }

        let moved = photos.remove(from);
        photos.insert(to, moved);
        number(photos).await?;
        audit::changed(
            Some(actor),
            AuditAction::VehicleUpdated,
            &boat,
            Some(json!({ "place": from + 1 })),
            json!({ "place": to + 1 }),
        )
        .await
    })
    .await
}

pub async fn remove(actor: &User, photo: &BoatPhoto) -> laravel::Result<()> {
    atomically(async || {
        let boat = boats::lock(photo.vehicle_id).await?;
        let mut photos = all(boat.id).await?;
        let place = photos.iter().position(|other| other.id == photo.id).or_abort(404)?;
        let photo = photos.remove(place);

        photo.clone().delete().await?;
        number(photos).await?;
        pictures::delete(photo.files()).await?;
        audit::changed(
            Some(actor),
            AuditAction::VehiclePhotoRemoved,
            &boat,
            None,
            json!({ "photo": photo.description }),
        )
        .await
    })
    .await
}

async fn number(photos: Vec<BoatPhoto>) -> laravel::Result<()> {
    for (position, mut photo) in photos.into_iter().enumerate() {
        update!(photo {
            position: i32::try_from(position)?
        })
        .await?;
    }

    Ok(())
}
