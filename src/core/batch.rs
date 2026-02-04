use crate::core::processor;
use crate::utils::{archive::InMemoryZip, filename};
use anyhow::{Context, Result};
use rayon::prelude::*;
use tracing::error;

pub struct RawImage {
    pub name: String,
    pub data: Vec<u8>,
}

/// Processes a batch of images in parallel and returns a ZIP archive as bytes.
pub fn process_batch(images: Vec<RawImage>, quality: f32) -> Result<Vec<u8>> {
    // Process images in parallel using Rayon
    let processed_images: Vec<Result<(String, Vec<u8>)>> = images
        .into_par_iter()
        .map(|img| {
            let webp_data = processor::process_image_to_webp(&img.data, quality)?;
            
            let new_name = filename::change_extension_to_webp(&img.name);
                
            Ok((new_name, webp_data))
        })
        .collect();

    // Write to zip sequentially
    let mut zip = InMemoryZip::new();
    for res in processed_images {
        match res {
            Ok((name, data)) => {
                zip.add_file(&name, &data)?;
            },
            Err(e) => {
                error!("Failed to process an image in batch: {}", e);
                // We choose to continue or fail? Current logic fails the batch.
                return Err(e).context("Batch processing failed");
            }
        }
    }

    zip.finish().context("Failed to finalize zip")
}
