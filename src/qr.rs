use qrcode::QrCode;
use qrcode::render::svg;

/// A picture that a phone's camera reads, as SVG.
pub fn svg(text: &str) -> laravel::Result<String> {
    Ok(QrCode::new(text)
        .map_err(|error| laravel::Error::msg(format!("no QR code: {error}")))?
        .render::<svg::Color>()
        .min_dimensions(200, 200)
        .build())
}
