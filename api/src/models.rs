//! Structures échangées avec la base et avec le frontend (JSON en camelCase).

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Sensor {
    pub id: i32,
    pub name: String,
    pub habitat: String,
    pub latitude: f64,
    pub longitude: f64,
    pub installed_at: DateTime<Utc>,
    /// Date du dernier enregistrement reçu (None si aucun).
    pub last_recording_at: Option<DateTime<Utc>>,
    /// ACI moyen des dernières 24 heures.
    pub aci_24h: Option<f64>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Recording {
    pub id: i64,
    pub sensor_id: i32,
    pub recorded_at: DateTime<Utc>,
    pub duration_s: f32,
    pub aci: f32,
    pub ndsi: Option<f32>,
    pub bi: Option<f32>,
    pub event_count: i32,
    /// true si le fichier audio est disponible (écoute et spectrogramme).
    pub has_audio: bool,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SoundEvent {
    pub start_s: f32,
    pub end_s: f32,
    pub peak_hz: f32,
}

/// Agrégat journalier des indices d'un capteur.
#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct DailyIndices {
    pub day: NaiveDate,
    pub recordings: i64,
    pub aci_avg: Option<f64>,
    pub ndsi_avg: Option<f64>,
    pub events: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpectrogramImage {
    pub width: usize,
    pub height: usize,
    /// Fréquence du haut de l'image, en Hz (la moitié de la fréquence d'échantillonnage).
    pub max_hz: f32,
    pub duration_s: f32,
    /// Une valeur 0–255 par pixel, ligne par ligne, ligne 0 = aigus.
    pub pixels: Vec<u8>,
}

#[derive(Debug, Deserialize)]
pub struct NewRecordingQuery {
    pub sensor_id: i32,
    pub recorded_at: DateTime<Utc>,
}
