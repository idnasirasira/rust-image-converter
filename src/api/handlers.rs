use axum::{
    extract::{Multipart, Query, State},
    http::header,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use std::sync::Arc;
use tracing::info;
use crate::error::AppError;
use crate::core::processor;
use crate::utils::filename;
use crate::AppState;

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
    State(state): State<Arc<AppState>>,
    Query(params): Query<ConvertParams>,
    mut multipart: Multipart,
) -> Result<Response, AppError> {
    while let Some(field) = multipart.next_field().await? {
        let content_type = field.content_type().unwrap_or("").to_string();
        
        if content_type.starts_with("image/") {
            let file_name = field.file_name().unwrap_or("image").to_string();

            // Sanitize filename
            if !filename::is_safe_filename(&file_name) {
                return Err(AppError::BadRequest("Invalid filename".to_string()));
            }

            let data = field.bytes().await?;

            info!("Processing single image: {} ({} bytes)", file_name, data.len());

            // Acquire semaphore permit to limit concurrency
            let _permit = state.semaphore.acquire().await.map_err(|_| {
                AppError::InternalError(anyhow::anyhow!("Semaphore closed"))
            })?;

            // Offload CPU-intensive work to a blocking thread
            let quality = params.quality;
            let webp_data = tokio::task::spawn_blocking(move || {
                processor::process_image_to_webp(&data, quality)
            })
            .await
            .map_err(|e| AppError::InternalError(e.into()))??;

            let new_filename = filename::change_extension_to_webp(&file_name);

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
    State(state): State<Arc<AppState>>,
    Query(params): Query<ConvertParams>,
    mut multipart: Multipart,
) -> Result<Response, AppError> {

    let mut has_files = false;

    let mut images = Vec::new();

    while let Some(field) = multipart.next_field().await? {
        let content_type = field.content_type().unwrap_or("").to_string();
        if content_type.starts_with("image/") {
            let name = field.file_name().unwrap_or("unknown").to_string();
            
            // Sanitize filename
             if !filename::is_safe_filename(&name) {
                return Err(AppError::BadRequest("Invalid filename in batch".to_string()));
            }

            let data = field.bytes().await?.to_vec();
            images.push(crate::core::batch::RawImage { name, data });
            has_files = true;
        }
    }

    if !has_files {
        return Err(AppError::BadRequest("No image files found".to_string()));
    }

    info!("Processing bulk batch of {} images", images.len());

    // Acquire semaphore permit. 
    // Note: This limits *batches*, not individual images in Rayon.
    // Ideally we might want to semaphore *per image*, but since Rayon handles parallelism internally, 
    // strictly limiting the number of *concurrent heavy tasks (batches)* is a good coarse-grained control.
    let _permit = state.semaphore.acquire().await.map_err(|_| {
        AppError::InternalError(anyhow::anyhow!("Semaphore closed"))
    })?;

    let quality = params.quality;
    let result_zip_bytes = tokio::task::spawn_blocking(move || {
        crate::core::batch::process_batch(images, quality)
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
