use std::io::Cursor;

use app::actions::{data_exports, package_photos};
use app::models::{AuditAction, AuditLog, PackagePhoto, PackageStatus, Post, TourPackage, User};
use app::testing::{isla_verde, red_carabao};
use app::{pictures, tenancy};
use image::{ExtendedColorType, ImageEncoder, ImageFormat, ImageReader};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

/// A camera's photo: 3 pixels wide and 2 high, with a note to turn it a quarter and a secret in its hidden data.
fn sideways_photo() -> Vec<u8> {
    let mut exif =
        b"MM\0*\0\0\0\x08\0\x02\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\x01\x0e\0\x02\0\0\0\x0f\0\0\0\x26\0\0\0\0".to_vec();
    exif.extend_from_slice(b"SECRET LOCATION\0");
    let mut file = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, 90);
    encoder.set_exif_metadata(exif).unwrap();
    encoder
        .write_image(&[200; 3 * 2 * 3], 3, 2, ExtendedColorType::Rgb8)
        .unwrap();

    file
}

async fn upload(app: &Application, by: &User, package: &TourPackage, photo: Attachment) -> TestResponse {
    app.post(format!("/packages/{}/photos", package.id))
        .acting_as(by)
        .attach("photo", photo)
        .form([("description", "Two tarsiers on a branch")])
        .await
}

fn size_of(picture: &[u8]) -> (u32, u32) {
    ImageReader::new(Cursor::new(picture))
        .with_guessed_format()
        .unwrap()
        .into_dimensions()
        .unwrap()
}

#[laravel::test]
async fn a_photo_is_kept_in_three_sizes_with_its_description(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    red_carabao().await?;
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().create().await?;

    upload(&app, &manager, &package, Attachment::fake_image("boat.png", 2000, 1000))
        .await
        .assert_redirect();
    let photo = &package_photos::all(package.id).await?[0];
    assert_eq!(photo.description, "Two tarsiers on a branch");
    assert_eq!((photo.width, photo.height), (1600, 800));

    for (file, width) in photo.files().iter().zip([480, 960, 1600]) {
        let picture = app.get(format!("/pictures/{file}")).await;
        picture
            .assert_ok()
            .assert_header("content-type", "image/jpeg")
            .assert_header("cache-control", "private, max-age=31536000, immutable");
        assert_eq!(size_of(picture.bytes()), (width, width / 2));
    }

    // A small one isn't blown up...
    upload(&app, &manager, &package, Attachment::fake_image("small.png", 300, 200))
        .await
        .assert_redirect();
    assert_eq!(package_photos::all(package.id).await?[1].files().len(), 1);
    app.get(format!("/packages/{}/edit", package.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("photos", 2);

    // The company can take its pictures along when it leaves...
    let mut export = zip::ZipArchive::new(Cursor::new(data_exports::zip().await?))?;
    let largest = photo.files().pop().unwrap();
    assert!(export.by_name(&format!("pictures/{largest}"))?.size() > 0);

    Ok(())
}

#[laravel::test]
async fn only_real_pictures_of_an_allowed_kind_and_size_are_kept(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    red_carabao().await?;
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().create().await?;
    let mut broken = b"\x89PNG\r\n\x1a\n".to_vec();
    broken.extend_from_slice(&[7; 100]);

    for wrong in [
        Attachment::from_data(b"<script>alert(1)</script>".to_vec(), "photo.jpg"),
        Attachment::from_data(b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec(), "photo.svg"),
        Attachment::from_data(b"GIF89a\x01\0\x01\0\0\0\0;".to_vec(), "photo.png"),
        Attachment::from_data(broken, "photo.png"),
        Attachment::fake("photo.png", 10_300),
    ] {
        upload(&app, &manager, &package, wrong).await.assert_invalid(&["photo"]);
    }

    app.post(format!("/packages/{}/photos", package.id))
        .acting_as(&manager)
        .attach("photo", Attachment::fake_image("boat.png", 30, 20))
        .await
        .assert_invalid(&["description"]);
    assert!(package_photos::all(package.id).await?.is_empty());
    disk.assert_missing("companies").await;

    Ok(())
}

#[laravel::test]
async fn a_photo_is_turned_upright_and_loses_its_hidden_data(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    red_carabao().await?;
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().create().await?;
    let original = sideways_photo();
    assert!(original.windows(6).any(|part| part == b"SECRET"));

    upload(&app, &manager, &package, Attachment::from_data(original, "photo.jpg"))
        .await
        .assert_redirect();
    let file = package_photos::all(package.id).await?[0].files().remove(0);
    let kept = pictures::read(&file).await?.unwrap();
    assert_eq!(size_of(&kept), (2, 3));
    assert!(!kept.windows(6).any(|part| part == b"SECRET"));

    Ok(())
}

#[laravel::test]
async fn photos_can_be_moved_described_and_removed(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    red_carabao().await?;
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().create().await?;

    for _ in 0..3 {
        upload(&app, &manager, &package, Attachment::fake_image("boat.png", 30, 20))
            .await
            .assert_redirect();
    }

    let ids = async || -> laravel::Result<Vec<u64>> {
        Ok(package_photos::all(package.id)
            .await?
            .iter()
            .map(|photo| photo.id)
            .collect())
    };
    let [first, second, third] = ids().await?[..] else {
        panic!("three photos")
    };
    app.put(format!("/package-photos/{third}/position"))
        .acting_as(&manager)
        .form([("position", "0")])
        .await
        .assert_redirect();
    assert_eq!(ids().await?, [third, first, second]);

    app.put(format!("/package-photos/{first}"))
        .acting_as(&manager)
        .form([("description", "A white beach")])
        .await
        .assert_redirect();
    assert_eq!(PackagePhoto::find_or_fail(first).await?.description, "A white beach");

    let file = PackagePhoto::find_or_fail(third).await?.files().remove(0);
    let path = pictures::path(&file).await?;
    disk.assert_exists(&path).await;
    app.delete(format!("/package-photos/{third}"))
        .acting_as(&manager)
        .await
        .assert_redirect();
    disk.assert_missing(&path).await;
    assert_eq!(ids().await?, [first, second]);
    assert_eq!(PackagePhoto::find_or_fail(first).await?.position, 0);

    let history = AuditLog::query()
        .filter(AuditLog::actor_id.eq(manager.id))
        .order_by(AuditLog::id.asc())
        .get()
        .await?;
    let actions: Vec<_> = history.iter().map(|entry| entry.action).collect();
    assert_eq!(
        actions[3..],
        [
            AuditAction::PackagePhotoMoved,
            AuditAction::PackagePhotoDescribed,
            AuditAction::PackagePhotoRemoved
        ]
    );

    Ok(())
}

#[laravel::test]
async fn a_copied_package_has_photos_of_its_own(app: Application) -> laravel::Result<()> {
    red_carabao().await?;
    let _disk = storage::fake("local")?;
    let manager = User::factory().create().await?;
    let package = create!(TourPackage::factory().published() { title: "Bohol", slug: "bohol" }).await?;
    upload(&app, &manager, &package, Attachment::fake_image("boat.png", 600, 300))
        .await
        .assert_redirect();

    for address in ["bohol-copy", "bohol-copy-2"] {
        app.post(format!("/packages/{}/copies", package.id))
            .acting_as(&manager)
            .await
            .assert_redirect();
        let copy = TourPackage::query()
            .filter(TourPackage::slug.eq(address))
            .sole()
            .await?;
        assert_eq!(
            (copy.title.as_str(), copy.status),
            ("Copy of Bohol", PackageStatus::Draft)
        );
        assert!(copy.published_at.is_none() && copy.itinerary == package.itinerary);
        let photo = PackagePhoto::query()
            .filter(PackagePhoto::tour_package_id.eq(copy.id))
            .sole()
            .await?;

        // Removing the photo of the copy leaves the first package's picture alone...
        app.delete(format!("/package-photos/{}", photo.id))
            .acting_as(&manager)
            .await
            .assert_redirect();
    }

    let photo = PackagePhoto::query().sole().await?;
    assert_eq!(photo.tour_package_id, package.id);
    for file in photo.files() {
        app.get(format!("/pictures/{file}")).await.assert_ok();
    }

    Ok(())
}

#[laravel::test]
async fn a_package_holds_twenty_photos(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    red_carabao().await?;
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().create().await?;
    PackagePhoto::factory()
        .for_(PackagePhoto::tour_package, &package)
        .count(19)
        .create()
        .await?;

    let add = async || upload(&app, &manager, &package, Attachment::fake_image("boat.png", 30, 20)).await;
    add().await.assert_redirect().assert_valid(&["photo"]);
    add().await.assert_invalid(&["photo"]);

    Ok(())
}

#[laravel::test]
async fn a_picture_opens_only_at_its_own_company(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let home = red_carabao().await?;
    isla_verde("liza@example.com").await?;
    let manager = User::factory().create().await?;
    let package = TourPackage::factory().create().await?;
    upload(&app, &manager, &package, Attachment::fake_image("boat.png", 30, 20)).await;
    let file = package_photos::all(package.id).await?[0].files().remove(0);

    app.get(format!("/pictures/{file}")).await.assert_ok();

    for elsewhere in [
        format!("http://isla-verde.tourkada.test/pictures/{file}"),
        format!("http://admin.tourkada.test/pictures/{file}"),
        // Not even by naming the other company's folder...
        format!("http://isla-verde.tourkada.test/pictures/..%2F{}%2F{file}", home.id),
        format!("http://isla-verde.tourkada.test/pictures/%2E%2E%2F{}%2F{file}", home.id),
        "/pictures/..".to_owned(),
        "/pictures/missing.jpg".to_owned(),
    ] {
        app.get(&elsewhere).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn the_logo_is_shown_on_pages_and_emails_until_it_is_removed(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    red_carabao().await?;
    let admin = User::factory().admin().create().await?;
    let send = async |logo: Attachment| app.post("/settings/logo").acting_as(&admin).attach("logo", logo).await;

    send(Attachment::from_data(b"<svg/>".to_vec(), "logo.png"))
        .await
        .assert_invalid(&["logo"]);
    send(Attachment::fake_image("logo.png", 1280, 240))
        .await
        .assert_redirect_to("/settings/company");
    let first = tenancy::company().await?.logo.unwrap();
    let kept = pictures::read(&first).await?.unwrap();
    assert_eq!(size_of(&kept), (640, 120));
    assert_eq!(image::guess_format(&kept).unwrap(), ImageFormat::Png);
    app.get("/login").await.assert_inertia().equals("site.logo", &first);

    let email = laravel::mail::render(app::mail::StaffInvitation::to(&admin).await?)?;
    assert!(
        email
            .html()
            .unwrap()
            .contains(&format!("http://red-carabao.tourkada.test/pictures/{first}"))
    );

    send(Attachment::fake_image("logo.png", 64, 64)).await.assert_redirect();
    let second = tenancy::company().await?.logo.unwrap();
    assert_ne!(first, second);
    app.delete("/settings/logo").acting_as(&admin).await.assert_redirect();
    assert_eq!(tenancy::company().await?.logo, None);
    let entries = AuditLog::query()
        .filter(AuditLog::action.eq(AuditAction::CompanyUpdated))
        .count()
        .await?;
    assert_eq!(entries, 3);
    disk.assert_missing(&pictures::path(&first).await?).await;
    disk.assert_missing(&pictures::path(&second).await?).await;

    Ok(())
}

#[laravel::test]
async fn a_posts_photo_is_replaced_and_removed_with_its_files(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    red_carabao().await?;
    let manager = User::factory().create().await?;
    let post = Post::factory().create().await?;
    let path = format!("/posts/{}", post.id);
    let add = async |photo| {
        app.post(format!("{path}/cover"))
            .acting_as(&manager)
            .attach("photo", photo)
            .form([("description", "A white beach")])
            .await
    };
    let file = async || -> laravel::Result<String> {
        let cover = Post::find_or_fail(post.id).await?.cover.expect("a photo");
        assert_eq!(cover.description, "A white beach");

        pictures::path(&cover.files()[0]).await
    };

    add(Attachment::from_data(b"not a picture".to_vec(), "beach.png"))
        .await
        .assert_invalid(&["photo"]);
    add(Attachment::fake_image("beach.png", 30, 20)).await.assert_valid(&[]);
    let first = file().await?;
    disk.assert_exists(&first).await;

    add(Attachment::fake_image("beach.png", 40, 20)).await.assert_valid(&[]);
    let second = file().await?;
    disk.assert_missing(&first).await;
    disk.assert_exists(&second).await;

    app.delete(format!("{path}/cover"))
        .acting_as(&manager)
        .await
        .assert_valid(&[]);
    assert!(Post::find_or_fail(post.id).await?.cover.is_none());
    disk.assert_missing(&second).await;

    add(Attachment::fake_image("beach.png", 50, 20)).await.assert_valid(&[]);
    let third = file().await?;
    app.delete(&path).acting_as(&manager).await.assert_redirect_to("/posts");
    disk.assert_missing(&third).await;
    app.assert_model_missing(&post).await;

    Ok(())
}
