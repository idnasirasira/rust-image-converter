

use anyhow::{Result, Context};

/// Converts an image byte stream to WebP format.
/// 
/// # Arguments
/// * `image_data` - Raw bytes of the image file
/// * `quality` - WebP quality factor (0.0 - 100.0). Standard is often around 80.0
/// 
/// # Returns
/// * `Vec<u8>` - The encoded WebP image bytes
pub fn process_image_to_webp(image_data: &[u8], quality: f32) -> Result<Vec<u8>> {
    // Decode with DoS limits
    let mut reader = image::io::Reader::new(std::io::Cursor::new(image_data));
    reader = reader.with_guessed_format().context("Failed to detect image format")?;
    let format = reader.format();

    // Limit: 8Kres, 512MB mem
    let mut limits = image::io::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(512 * 1024 * 1024);
    reader.limits(limits);

    let img = reader.decode().map_err(|e| {
        anyhow::anyhow!("Failed to decode image ({:?}): {}", format, e)
    })?;

    // Ensure RGBA8 format
    let rgba_image = img.into_rgba8();
    
    let (width, height) = rgba_image.dimensions();
    let encoder = webp::Encoder::from_rgba(rgba_image.as_raw(), width, height);

    // Encode to WebP
    let webp_memory = encoder.encode(quality);
    
    Ok(webp_memory.to_vec())
}
