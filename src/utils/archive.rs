use anyhow::{Context, Result};
use std::io::{Cursor, Write};
use zip::write::FileOptions;

pub struct InMemoryZip {
    writer: zip::ZipWriter<Cursor<Vec<u8>>>,
}

impl InMemoryZip {
    pub fn new() -> Self {
        let buffer = Cursor::new(Vec::new());
        let writer = zip::ZipWriter::new(buffer);
        Self { writer }
    }

    pub fn add_file(&mut self, filename: &str, content: &[u8]) -> Result<()> {
        let options = FileOptions::default()
            .compression_method(zip::CompressionMethod::Stored) // Faster, since WebP is already compressed
            .unix_permissions(0o644);

        self.writer.start_file(filename, options)
            .context("Failed to start file in zip")?;
            
        self.writer.write_all(content)
            .context("Failed to write content to zip")?;
            
        Ok(())
    }

    pub fn finish(mut self) -> Result<Vec<u8>> {
        let cursor = self.writer.finish()
            .context("Failed to finish zip archive")?;
        Ok(cursor.into_inner())
    }
}
