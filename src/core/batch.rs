use crate::core::processor;
use crate::utils::{archive::InMemoryZip, filename};
use anyhow::{Context, Result};
use rayon::prelude::*;
use tracing::error;

pub struct RawImage {
    pub name: String,
    pub data: Vec<u8>,
}

/// Processes a batch of images in parallel, returning a ZIP archive as bytes.
/// 
/// Returns a ZIP containing converted images and potentially an `errors.txt` log.
pub fn process_batch(images: Vec<RawImage>, quality: f32) -> Result<Vec<u8>> {
    // Parallel processing via Rayon (tracking errors)
    let processed_images: Vec<_> = images
        .into_par_iter()
        .map(|img| {
            let name = img.name.clone();
            match processor::process_image_to_webp(&img.data, quality) {
                Ok(data) => {
                     let new_name = filename::change_extension_to_webp(&name);
                     Ok((new_name, data))
                },
                Err(e) => Err((name, e)),
            }
        })
        .collect();

    // Create zip archive
    let mut zip = InMemoryZip::new();
    let mut errors = Vec::new();
    let mut success_count = 0;

    for res in processed_images {
        match res {
            Ok((name, data)) => {
                if let Err(e) = zip.add_file(&name, &data) {
                     error!("Failed to add converted file {} to zip: {}", name, e);
                     errors.push(format!("Failed to save {}: {}", name, e));
                } else {
                    success_count += 1;
                }
            },
            Err((name, e)) => {
                error!("Failed to process image {}: {}", name, e);
                errors.push(format!("Failed to convert {}: {}", name, e));
            }
        }
    }

    if !errors.is_empty() {
        let error_log = errors.join("\n");
        // Add error log to zip
        let _ = zip.add_file("errors.txt", error_log.as_bytes());
    }
    
    // Fail if input was empty and no errors (edge case)
    if success_count == 0 && errors.is_empty() {
        // Empty batch check
        return Err(anyhow::anyhow!("No images processed"));
    }

    zip.finish().context("Failed to finalize zip")
}
