//! Rangement des fichiers WAV sur disque.

use std::path::{Path, PathBuf};

/// Chemin relatif d'un enregistrement : `<capteur>/<id>.wav`.
pub fn relative_path(sensor_id: i32, recording_id: i64) -> String {
    format!("{sensor_id}/{recording_id}.wav")
}

pub fn absolute(storage_dir: &Path, relative: &str) -> PathBuf {
    storage_dir.join(relative)
}

pub async fn save(storage_dir: &Path, relative: &str, bytes: &[u8]) -> std::io::Result<()> {
    let path = absolute(storage_dir, relative);
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    tokio::fs::write(path, bytes).await
}

// TODO: À implémenter par le développeur (RAM-026) — permettre de stocker les fichiers sur un
// stockage objet compatible S3 (MinIO en local) au lieu du disque, selon une variable STORAGE_BACKEND.
