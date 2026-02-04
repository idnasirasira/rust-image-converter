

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
    // 1. Decode the image (CPU intensive) with LIMITS
    // Prevent "Decompression Bomb" attacks (e.g. 30k x 30k px file)
    let mut reader = image::io::Reader::new(std::io::Cursor::new(image_data));
    reader = reader.with_guessed_format().context("Failed to detect image format")?;

    // Security: Limit dimensions to 8K (8192x8192) to prevent excessive RAM usage
    let mut limits = image::io::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(512 * 1024 * 1024); // 512MB max internal buffer
    reader.limits(limits);

    let img = reader.decode().context("Failed to decode image (limit exceeded or invalid format)")?;

    // Convert to RGBA8 to ensure consistent memory layout and owned data
    // This allows us to hold onto the data while the encoder borrows it
    let rgba_image = img.into_rgba8();
    
    let (width, height) = rgba_image.dimensions();
    let encoder = webp::Encoder::from_rgba(rgba_image.as_raw(), width, height);

    // Encode with quality (0.0 - 100.0)
    let webp_memory = encoder.encode(quality);
    
    // Convert to owned Vec<u8>
    Ok(webp_memory.to_vec())
}
