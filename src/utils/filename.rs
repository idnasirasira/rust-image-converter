use std::path::Path;

/// Checks if a filename is safe to use (prevents path traversal).
///
/// # Arguments
/// * `filename` - The name of the file to check.
///
/// # Returns
/// * `true` if safe, `false` otherwise.
pub fn is_safe_filename(filename: &str) -> bool {
    !filename.contains("..") && !filename.starts_with('/') && !filename.contains('\\')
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
