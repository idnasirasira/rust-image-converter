use axum::{
    extract::{Multipart, Query},
    http::header,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use std::path::Path;
use tracing::{error, info};

use crate::core::processor;
use crate::error::AppError;
use crate::utils::archive::InMemoryZip;

#[derive(Deserialize)]
pub struct ConvertParams {
    #[serde(default = "default_quality")]
    quality: f32,
}

fn default_quality() -> f32 {
    80.0
}

/// Handler for single image conversion
pub async fn convert_single(
    Query(params): Query<ConvertParams>,
    mut multipart: Multipart,
) -> Result<Response, AppError> {
    while let Some(field) = multipart.next_field().await? {
        // We only process the first file field we find
        let content_type = field.content_type().unwrap_or("").to_string();
        
        if content_type.starts_with("image/") {
            let file_name = field.file_name().unwrap_or("image").to_string();
            let data = field.bytes().await?;

            info!("Processing single image: {} ({} bytes)", file_name, data.len());

            // Offload CPU-intensive work to a blocking thread
            let quality = params.quality;
            let webp_data = tokio::task::spawn_blocking(move || {
                processor::process_image_to_webp(&data, quality)
            })
            .await
            .map_err(|e| AppError::InternalError(e.into()))??;

            // Set simple filename change
            let new_filename = Path::new(&file_name)
                .with_extension("webp")
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string();

            return Ok((
                [(header::CONTENT_TYPE, "image/webp"), 
                 (header::CONTENT_DISPOSITION, &format!("attachment; filename=\"{}\"", new_filename))],
                webp_data,
            ).into_response());
        }
    }

    Err(AppError::BadRequest("No image file found in multipart data".to_string()))
}

/// Handler for bulk image conversion
pub async fn convert_bulk(
    Query(params): Query<ConvertParams>,
    mut multipart: Multipart,
) -> Result<Response, AppError> {

    let mut has_files = false;

    // We collect all files first. 
    // WARNING: In a real production system with huge uploads, strictly streaming or saving to temp disk might be safer.
    // For "High Performance In-Memory" constraint, this holds everything in RAM.
    struct ImageFile {
        name: String,
        data: Vec<u8>,
    }
    let mut images = Vec::new();

    while let Some(field) = multipart.next_field().await? {
        let content_type = field.content_type().unwrap_or("").to_string();
        if content_type.starts_with("image/") {
            let name = field.file_name().unwrap_or("unknown").to_string();
            let data = field.bytes().await?.to_vec();
            images.push(ImageFile { name, data });
            has_files = true;
        }
    }

    if !has_files {
        return Err(AppError::BadRequest("No image files found".to_string()));
    }

    info!("Processing bulk batch of {} images", images.len());

    // Process images in parallel using Rayon
    // We wrap this inside spawn_blocking so we don't block the Tokio runtime
    let quality = params.quality;
    let result_zip_bytes = tokio::task::spawn_blocking(move || -> Result<Vec<u8>, AppError> {
        // Use rayon to process images in parallel
        // We need to move ownership of data into the parallel iterator
        use rayon::prelude::*;
        
        let processed_images: Vec<Result<(String, Vec<u8>), AppError>> = images
            .into_par_iter()
            .map(|img| {
                let webp_data = processor::process_image_to_webp(&img.data, quality)
                    .map_err(|e| AppError::InternalError(e))?; // Map processor error
                
                let new_name = Path::new(&img.name)
                    .with_extension("webp")
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_string();
                    
                Ok((new_name, webp_data))
            })
            .collect();

        // Write to zip sequentially (zip writer is not thread safe usually)
        let mut zip = InMemoryZip::new();
        for res in processed_images {
            match res {
                Ok((name, data)) => {
                    zip.add_file(&name, &data)?;
                },
                Err(e) => {
                    // Log error but maybe continue? Or fail whole batch?
                    // For now, let's fail the batch if one fails, or we could skip.
                    error!("Failed to process an image in batch: {}", e);
                    return Err(e); 
                }
            }
        }

        Ok(zip.finish()?)
    })
    .await
    .map_err(|e| AppError::InternalError(e.into()))??;

    Ok((
        [
            (header::CONTENT_TYPE, "application/zip"),
            (header::CONTENT_DISPOSITION, "attachment; filename=\"images_converted.zip\""),
        ],
        result_zip_bytes,
    ).into_response())
}
