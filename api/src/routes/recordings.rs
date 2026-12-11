use crate::error::{AppError, AppResult};
use crate::models::{NewRecordingQuery, Recording, SoundEvent, SpectrogramImage};
use crate::{storage, AppState};
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use ramage_engine::spectrogram::Spectrogram;
use ramage_engine::{analyze, wav, Analysis};
use serde::{Deserialize, Serialize};

const RECORDING_SELECT: &str = "
    SELECT id, sensor_id, recorded_at, duration_s, aci, ndsi, bi, event_count,
           (file_path IS NOT NULL) AS has_audio
    FROM recordings";

#[derive(Deserialize)]
pub struct ListQuery {
    sensor_id: i32,
    limit: Option<i64>,
}

/// `GET /api/recordings?sensor_id=1&limit=20` — derniers enregistrements d'un capteur.
pub async fn list(
    State(state): State<AppState>,
    Query(q): Query<ListQuery>,
) -> AppResult<Json<Vec<Recording>>> {
    // TODO: À implémenter par le développeur (RAM-009) — pagination (?before=<date>) et filtre par période
    let rows = sqlx::query_as::<_, Recording>(&format!(
        "{RECORDING_SELECT} WHERE sensor_id = $1 ORDER BY recorded_at DESC LIMIT $2"
    ))
    .bind(q.sensor_id)
    .bind(q.limit.unwrap_or(20).clamp(1, 200))
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingDetail {
    #[serde(flatten)]
    recording: Recording,
    events: Vec<SoundEvent>,
}

/// `GET /api/recordings/:id` — un enregistrement et ses événements sonores.
pub async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<Json<RecordingDetail>> {
    let recording = sqlx::query_as::<_, Recording>(&format!("{RECORDING_SELECT} WHERE id = $1"))
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("enregistrement"))?;
    let events = sqlx::query_as::<_, SoundEvent>(
        "SELECT start_s, end_s, peak_hz FROM sound_events WHERE recording_id = $1 ORDER BY start_s",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(RecordingDetail { recording, events }))
}

async fn load_wav(state: &AppState, id: i64) -> AppResult<Vec<u8>> {
    let path: Option<(Option<String>,)> =
        sqlx::query_as("SELECT file_path FROM recordings WHERE id = $1")
            .bind(id)
            .fetch_optional(&state.db)
            .await?;
    let relative = path
        .ok_or(AppError::NotFound("enregistrement"))?
        .0
        .ok_or(AppError::NotFound("fichier audio"))?;
    Ok(tokio::fs::read(storage::absolute(&state.config.storage_dir, &relative)).await?)
}

/// `GET /api/recordings/:id/audio` — le fichier WAV, pour l'écoute dans le navigateur.
pub async fn audio(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<impl IntoResponse> {
    let bytes = load_wav(&state, id).await?;
    Ok(([(header::CONTENT_TYPE, "audio/wav")], bytes))
}

#[derive(Deserialize)]
pub struct SpectroQuery {
    width: Option<usize>,
    height: Option<usize>,
}

/// `GET /api/recordings/:id/spectrogram?width=800&height=160` — image du spectrogramme, en JSON.
pub async fn spectrogram(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Query(q): Query<SpectroQuery>,
) -> AppResult<Json<SpectrogramImage>> {
    let bytes = load_wav(&state, id).await?;
    let (width, height) = (
        q.width.unwrap_or(800).clamp(10, 2000),
        q.height.unwrap_or(160).clamp(10, 512),
    );
    // TODO: À implémenter par le développeur (RAM-019) — mettre en cache l'image calculée (elle ne change jamais)
    let image = tokio::task::spawn_blocking(move || -> AppResult<SpectrogramImage> {
        let audio = wav::read(&bytes).map_err(|e| AppError::Internal(e.to_string()))?;
        let spectro = Spectrogram::compute(&audio.samples, audio.sample_rate, 512, 256);
        Ok(SpectrogramImage {
            width,
            height,
            max_hz: audio.sample_rate as f32 / 2.0,
            duration_s: audio.duration_s(),
            pixels: spectro.to_image(width, height, 80.0),
        })
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))??;
    Ok(Json(image))
}

/// `POST /api/recordings?sensor_id=1&recorded_at=2026-12-11T06:30:00Z` — corps : fichier WAV.
///
/// Analyse le son, enregistre les indices et les événements, conserve le fichier.
pub async fn create(
    State(state): State<AppState>,
    Query(q): Query<NewRecordingQuery>,
    body: Bytes,
) -> AppResult<impl IntoResponse> {
    // TODO: À implémenter par le développeur (RAM-013) — exiger la clé d'API du capteur (en-tête X-Sensor-Key)
    let exists: Option<(i32,)> = sqlx::query_as("SELECT id FROM sensors WHERE id = $1")
        .bind(q.sensor_id)
        .fetch_optional(&state.db)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound("capteur"));
    }

    let bytes = body.to_vec();
    let analysis = {
        let bytes = bytes.clone();
        tokio::task::spawn_blocking(move || wav::read(&bytes).map(|audio| analyze(&audio)))
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .map_err(|e| AppError::BadRequest(e.to_string()))?
    };

    let id = insert_recording(&state, q.sensor_id, q.recorded_at, &analysis, Some(&bytes)).await?;
    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "id": id, "aci": analysis.aci, "events": analysis.events.len() })),
    ))
}

/// Enregistre une analyse en base (et le fichier s'il est fourni). Utilisé aussi par le seed.
pub async fn insert_recording(
    state: &AppState,
    sensor_id: i32,
    recorded_at: chrono::DateTime<chrono::Utc>,
    analysis: &Analysis,
    wav_bytes: Option<&[u8]>,
) -> AppResult<i64> {
    let mut tx = state.db.begin().await?;
    let (id,): (i64,) = sqlx::query_as(
        "INSERT INTO recordings (sensor_id, recorded_at, duration_s, aci, ndsi, bi, event_count)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(sensor_id)
    .bind(recorded_at)
    .bind(analysis.duration_s)
    .bind(analysis.aci)
    .bind(analysis.ndsi)
    .bind(analysis.bi)
    .bind(analysis.events.len() as i32)
    .fetch_one(&mut *tx)
    .await?;

    for e in &analysis.events {
        sqlx::query("INSERT INTO sound_events (recording_id, start_s, end_s, peak_hz) VALUES ($1, $2, $3, $4)")
            .bind(id)
            .bind(e.start_s)
            .bind(e.end_s)
            .bind(e.peak_hz)
            .execute(&mut *tx)
            .await?;
    }

    if let Some(bytes) = wav_bytes {
        let relative = storage::relative_path(sensor_id, id);
        storage::save(&state.config.storage_dir, &relative, bytes).await?;
        sqlx::query("UPDATE recordings SET file_path = $1 WHERE id = $2")
            .bind(&relative)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(id)
}
