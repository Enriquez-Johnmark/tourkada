//! Pictures that people upload. Each is redrawn before it's kept, so nothing hidden in the file is published, such as
//! the place where a photo was taken.

use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, Rgba, RgbaImage};
use laravel::db;
use laravel::head::Link;
use laravel::http::UploadedFile;
use laravel::storage::{self, Bytes, NotFound};
use laravel::task;

use crate::tenancy;

/// Copies of each photo, so that a phone doesn't download one made for a wide screen.
const WIDTHS: [u32; 2] = [480, 960];
const LARGEST_WIDTH: u32 = 1600;
const LOGO_SIZE: (u32, u32) = (640, 240);
/// Above what phones take, and below what would use up the server's memory.
const MAX_PIXELS_ACROSS: u32 = 12_000;
const MAX_MEMORY: u64 = 256 * 1024 * 1024;

pub const UNREADABLE: &str = "This picture can't be read. Save it again as a JPEG or PNG, then try again.";

pub struct Photo {
    /// The start of each copy's file name.
    pub name: String,
    pub width: i32,
    pub height: i32,
}

/// Keep a photo in the current company's folder. `None` means the file isn't a picture we can read.
pub async fn store_photo(file: &UploadedFile) -> laravel::Result<Option<Photo>> {
    let bytes = file.bytes().await?;
    let Some((copies, width, height)) = task::spawn_blocking(move || draw_photo(&bytes)).await? else {
        return Ok(None);
    };
    let photo = Photo {
        name: laravel::str::random(40),
        width,
        height,
    };

    for ((_, copy), file) in copies.into_iter().zip(files(&photo.name, width)) {
        storage::put(&path(&file).await?, copy).await?;
    }

    Ok(Some(photo))
}

/// Copy a photo's files, and return the name of the copies. `None` when a file is gone.
pub async fn copy(name: &str, width: i32) -> laravel::Result<Option<String>> {
    let copy = laravel::str::random(40);

    for (from, to) in files(name, width).iter().zip(files(&copy, width)) {
        match storage::copy(&path(from).await?, &path(&to).await?).await {
            Err(error) if error.is::<NotFound>() => return Ok(None),
            copied => copied?,
        }
    }

    Ok(Some(copy))
}

/// Keep a logo in the current company's folder, and return its file name.
pub async fn store_logo(file: &UploadedFile) -> laravel::Result<Option<String>> {
    let bytes = file.bytes().await?;
    let Some(logo) = task::spawn_blocking(move || draw_logo(&bytes)).await? else {
        return Ok(None);
    };
    let name = format!("{}.png", laravel::str::random(40));
    storage::put(&path(&name).await?, logo).await?;

    Ok(Some(name))
}

/// The file of each copy of a photo, smallest first.
pub fn files(name: &str, width: i32) -> Vec<String> {
    widths(width.unsigned_abs())
        .map(|width| format!("{name}-{width}.jpg"))
        .collect()
}

/// Ask for the page's main picture at once, instead of after the scripts have drawn the page. `sizes` must match the
/// `sizes` of that picture in the page, or the browser may load another copy as well.
pub fn preload(name: &str, width: i32, sizes: &str) -> Link {
    let copies: Vec<String> = files(name, width)
        .iter()
        .zip(widths(width.unsigned_abs()))
        .map(|(file, width)| format!("/pictures/{file} {width}w"))
        .collect();
    let first = format!("/pictures/{}", files(name, width)[0]);

    Link::new("preload", first)
        .attr("as", "image")
        .attr("imagesrcset", copies.join(", "))
        .attr("imagesizes", sizes)
        .attr("fetchpriority", "high")
}

/// Where one of the current company's pictures is kept. A name can't lead out of the company's folder.
pub async fn path(file: &str) -> laravel::Result<String> {
    let is_plain = file
        .split('.')
        .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-'));
    laravel::abort_unless(is_plain, 404)?;

    Ok(format!("companies/{}/{file}", tenancy::company().await?.id))
}

/// Delete pictures once the record that named them is gone for good.
pub async fn delete(files: Vec<String>) -> laravel::Result<()> {
    let mut paths = Vec::new();

    for file in &files {
        paths.push(path(file).await?);
    }

    db::after_commit(async move || {
        for path in paths {
            storage::delete(&path).await?;
        }

        Ok(())
    })
    .await
}

/// `None` when the file is gone.
pub async fn read(file: &str) -> laravel::Result<Option<Bytes>> {
    match storage::get(&path(file).await?).await {
        Err(error) if error.is::<NotFound>() => Ok(None),
        contents => contents.map(Some),
    }
}

fn widths(largest: u32) -> impl Iterator<Item = u32> {
    WIDTHS
        .into_iter()
        .filter(move |width| *width < largest)
        .chain([largest])
}

type Copies = Vec<(u32, Vec<u8>)>;

fn draw_photo(bytes: &[u8]) -> Option<(Copies, i32, i32)> {
    let photo = decode(bytes)?;
    let photo = if photo.width() > LARGEST_WIDTH {
        photo.resize(LARGEST_WIDTH, u32::MAX, FilterType::Lanczos3)
    } else {
        photo
    };
    // JPEG has no transparency, and what is behind it is often black...
    let mut photo = photo.into_rgba8();
    blend_on_white(&mut photo);
    let photo = DynamicImage::from(DynamicImage::from(photo).into_rgb8());

    let copies = widths(photo.width())
        .map(|width| {
            let copy = if width < photo.width() {
                photo.resize(width, u32::MAX, FilterType::Lanczos3)
            } else {
                photo.clone()
            };
            let mut file = Vec::new();
            copy.write_with_encoder(JpegEncoder::new_with_quality(&mut file, 80))
                .ok()?;

            Some((width, file))
        })
        .collect::<Option<Copies>>()?;

    Some((
        copies,
        i32::try_from(photo.width()).ok()?,
        i32::try_from(photo.height()).ok()?,
    ))
}

fn draw_logo(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut logo = decode(bytes)?;
    let (width, height) = LOGO_SIZE;

    if logo.width() > width || logo.height() > height {
        logo = logo.resize(width, height, FilterType::Lanczos3);
    }

    let mut file = Cursor::new(Vec::new());
    logo.write_to(&mut file, ImageFormat::Png).ok()?;

    Some(file.into_inner())
}

fn decode(bytes: &[u8]) -> Option<DynamicImage> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_PIXELS_ACROSS);
    limits.max_image_height = Some(MAX_PIXELS_ACROSS);
    limits.max_alloc = Some(MAX_MEMORY);

    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    reader.limits(limits);
    let mut decoder = reader.into_decoder().ok()?;
    // Phones save a photo sideways with a note to turn it, and the note is lost when it's redrawn...
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut picture = DynamicImage::from_decoder(decoder).ok()?;
    picture.apply_orientation(orientation);

    Some(picture)
}

fn blend_on_white(picture: &mut RgbaImage) {
    for Rgba([red, green, blue, alpha]) in picture.pixels_mut() {
        for color in [red, green, blue] {
            let shown = u32::from(*color) * u32::from(*alpha) + 255 * (255 - u32::from(*alpha));
            *color = u8::try_from(shown / 255).unwrap_or(u8::MAX);
        }

        *alpha = 255;
    }
}
