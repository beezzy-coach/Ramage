use std::env;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub cors_origin: String,
    /// Dossier où sont rangés les fichiers WAV reçus.
    pub storage_dir: PathBuf,
    /// Nombre de jours de données de démo à générer quand la base est vide.
    pub seed_days: i64,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://ramage:ramage@localhost:5432/ramage".into()),
            cors_origin: env::var("CORS_ORIGIN").unwrap_or_else(|_| "http://localhost:5173".into()),
            storage_dir: env::var("STORAGE_DIR")
                .unwrap_or_else(|_| "./data/recordings".into())
                .into(),
            seed_days: env::var("SEED_DAYS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(14),
        }
    }
}
