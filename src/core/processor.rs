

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
    // 1. Decode the image (CPU intensive)
    let img = image::load_from_memory(image_data)
        .context("Failed to decode image from memory")?;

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
