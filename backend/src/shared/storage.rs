use std::path::PathBuf;
use std::sync::Arc;

use bytes::Bytes;
use object_store::aws::AmazonS3Builder;
use object_store::path::Path as ObjectPath;
use object_store::{ObjectStore, ObjectStoreExt, PutPayload};
use tokio::fs;

use crate::config::AppConfig;
use crate::shared::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectedMime {
    Jpeg,
    Png,
    Pdf,
}

impl DetectedMime {
    pub fn content_type(self) -> &'static str {
        match self {
            DetectedMime::Jpeg => "image/jpeg",
            DetectedMime::Png => "image/png",
            DetectedMime::Pdf => "application/pdf",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            DetectedMime::Jpeg => "jpg",
            DetectedMime::Png => "png",
            DetectedMime::Pdf => "pdf",
        }
    }
}

pub fn detect_magic_mime(bytes: &[u8]) -> Option<DetectedMime> {
    if bytes.len() >= 3 && bytes[0..3] == [0xFF, 0xD8, 0xFF] {
        return Some(DetectedMime::Jpeg);
    }
    if bytes.len() >= 8 && bytes[0..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some(DetectedMime::Png);
    }
    if bytes.len() >= 5 && &bytes[0..5] == b"%PDF-" {
        return Some(DetectedMime::Pdf);
    }
    None
}

pub fn validate_logo_bytes(bytes: &[u8]) -> AppResult<DetectedMime> {
    const MAX_LOGO_BYTES: usize = 2 * 1024 * 1024;
    if bytes.is_empty() || bytes.len() > MAX_LOGO_BYTES {
        return Err(AppError::bad_request(
            "INVALID_FILE_SIZE",
            "Ukuran logo sekolah harus antara 1 byte hingga 2 MB.",
        ));
    }
    match detect_magic_mime(bytes) {
        Some(mime @ (DetectedMime::Jpeg | DetectedMime::Png)) => Ok(mime),
        _ => Err(AppError::bad_request(
            "INVALID_FILE_TYPE",
            "Logo sekolah harus berformat PNG atau JPEG yang valid.",
        )),
    }
}

pub fn validate_leave_attachment_bytes(bytes: &[u8]) -> AppResult<DetectedMime> {
    const MAX_ATTACHMENT_BYTES: usize = 5 * 1024 * 1024;
    if bytes.is_empty() || bytes.len() > MAX_ATTACHMENT_BYTES {
        return Err(AppError::bad_request(
            "INVALID_FILE_SIZE",
            "Ukuran lampiran surat maksimal 5 MB.",
        ));
    }
    match detect_magic_mime(bytes) {
        Some(mime) => Ok(mime),
        None => Err(AppError::bad_request(
            "INVALID_FILE_TYPE",
            "Lampiran harus berformat JPEG, PNG, atau PDF yang valid.",
        )),
    }
}

#[derive(Clone)]
pub struct StorageService {
    s3: Option<Arc<dyn ObjectStore>>,
    local_dir: PathBuf,
}

impl StorageService {
    pub fn from_config(config: &AppConfig) -> Self {
        let s3 = match (
            &config.s3_endpoint,
            &config.s3_access_key,
            &config.s3_secret_key,
        ) {
            (Some(endpoint), Some(access_key), Some(secret_key)) => {
                let allow_http = endpoint.starts_with("http://");
                match AmazonS3Builder::new()
                    .with_endpoint(endpoint)
                    .with_region(&config.s3_region)
                    .with_bucket_name(&config.s3_bucket)
                    .with_access_key_id(access_key)
                    .with_secret_access_key(secret_key)
                    .with_allow_http(allow_http)
                    .build()
                {
                    Ok(store) => {
                        tracing::info!(endpoint = %endpoint, bucket = %config.s3_bucket, "S3 storage configured");
                        Some(Arc::new(store) as Arc<dyn ObjectStore>)
                    }
                    Err(err) => {
                        tracing::warn!(error = ?err, "Failed to initialize S3 storage, falling back to local disk");
                        None
                    }
                }
            }
            _ => {
                tracing::info!(dir = %config.local_storage_dir, "Using local disk object storage");
                None
            }
        };

        Self {
            s3,
            local_dir: PathBuf::from(&config.local_storage_dir),
        }
    }

    pub async fn put_bytes(&self, key: &str, data: Bytes) -> AppResult<()> {
        if let Some(store) = &self.s3 {
            let path = ObjectPath::from(key);
            store
                .put(&path, PutPayload::from_bytes(data))
                .await
                .map_err(|e| AppError::Internal(format!("S3 upload failed: {e}")))?;
            return Ok(());
        }

        let target = self.safe_local_path(key)?;
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|e| AppError::Internal(format!("Create dir failed: {e}")))?;
        }
        fs::write(&target, &data)
            .await
            .map_err(|e| AppError::Internal(format!("Local write failed: {e}")))?;
        Ok(())
    }

    pub async fn get_bytes(&self, key: &str) -> AppResult<Bytes> {
        if let Some(store) = &self.s3 {
            let path = ObjectPath::from(key);
            let result = store
                .get(&path)
                .await
                .map_err(|_| AppError::not_found("FILE_NOT_FOUND", "Berkas tidak ditemukan."))?;
            let bytes = result
                .bytes()
                .await
                .map_err(|e| AppError::Internal(format!("S3 read failed: {e}")))?;
            return Ok(bytes);
        }

        let target = self.safe_local_path(key)?;
        let data = fs::read(&target)
            .await
            .map_err(|_| AppError::not_found("FILE_NOT_FOUND", "Berkas tidak ditemukan."))?;
        Ok(Bytes::from(data))
    }

    pub async fn delete(&self, key: &str) -> AppResult<()> {
        if let Some(store) = &self.s3 {
            let path = ObjectPath::from(key);
            store
                .delete(&path)
                .await
                .map_err(|e| AppError::Internal(format!("S3 delete failed: {e}")))?;
            return Ok(());
        }

        let target = self.safe_local_path(key)?;
        if target.exists() {
            fs::remove_file(&target)
                .await
                .map_err(|e| AppError::Internal(format!("Local delete failed: {e}")))?;
        }
        Ok(())
    }

    pub fn delete_async(self: Arc<Self>, key: String) {
        tokio::spawn(async move {
            if let Err(err) = self.delete(&key).await {
                tracing::warn!(key = %key, error = ?err, "Async storage delete failed");
            }
        });
    }

    fn safe_local_path(&self, key: &str) -> AppResult<PathBuf> {
        let cleaned = key.trim_start_matches('/');
        if cleaned.is_empty() || cleaned.contains("..") {
            return Err(AppError::bad_request("INVALID_KEY", "Path berkas tidak valid."));
        }
        Ok(self.local_dir.join(cleaned))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_jpeg_png_pdf_magic_bytes() {
        assert_eq!(detect_magic_mime(&[0xFF, 0xD8, 0xFF, 0xE0]), Some(DetectedMime::Jpeg));
        assert_eq!(
            detect_magic_mime(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00]),
            Some(DetectedMime::Png)
        );
        assert_eq!(detect_magic_mime(b"%PDF-1.7\n"), Some(DetectedMime::Pdf));
        assert_eq!(detect_magic_mime(b"GIF89a"), None);
    }

    #[test]
    fn logo_rejects_pdf_and_oversized() {
        assert!(validate_logo_bytes(b"%PDF-1.7\n").is_err());
        let big = vec![0xFFu8; 2 * 1024 * 1024 + 1];
        assert!(validate_logo_bytes(&big).is_err());
        assert!(validate_logo_bytes(&[0xFF, 0xD8, 0xFF, 0xE0]).is_ok());
    }
}
