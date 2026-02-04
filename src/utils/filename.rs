use std::path::Path;

/// Sanitizes filename (alphanumeric, dots, dashes, underscores).
/// Truncates to 255 chars and replaces invalid chars with '_'.
pub fn sanitize_filename(filename: &str) -> String {
    let sanitized: String = filename
        .chars()
        .map(|c| if c.is_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect();

    // Default to "upload" if empty
    let file_name = if sanitized.trim().is_empty() {
        "upload".to_string()
    } else {
        sanitized
    };
    
    // Replace ".." with "__" to prevent traversal
    let safe_name = file_name.replace("..", "__");


    // Truncate
    let mut final_name = safe_name;
    if final_name.len() > 255 {
        final_name.truncate(255);
    }
    
    final_name
}

/// Changes the file extension to .webp.
///
/// # Arguments
/// * `filename` - The original filename.
///
/// # Returns
/// * `String` - The new filename with .webp extension.
pub fn change_extension_to_webp(filename: &str) -> String {
    Path::new(filename)
        .with_extension("webp")
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "converted.webp".to_string())
}
