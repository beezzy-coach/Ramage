use crate::error::{AppError, AppResult};
use crate::models::{DailyIndices, Sensor};
use crate::AppState;
use axum::extract::{Path, Query, State};
use axum::Json;
use serde::Deserialize;

const SENSOR_SELECT: &str = "
    SELECT s.id, s.name, s.habitat, s.latitude, s.longitude, s.installed_at,
           (SELECT max(r.recorded_at) FROM recordings r WHERE r.sensor_id = s.id) AS last_recording_at,
           (SELECT avg(r.aci)::float8 FROM recordings r
             WHERE r.sensor_id = s.id AND r.recorded_at > now() - interval '24 hours') AS aci_24h
    FROM sensors s";

/// `GET /api/sensors` — tous les capteurs, avec leur activité récente.
pub async fn list(State(state): State<AppState>) -> AppResult<Json<Vec<Sensor>>> {
    // TODO: À implémenter par le développeur (RAM-017) — filtre ?bbox=ouest,sud,est,nord pour n'envoyer
    // que les capteurs visibles sur la carte (requête spatiale PostGIS).
    let sensors = sqlx::query_as::<_, Sensor>(&format!("{SENSOR_SELECT} ORDER BY s.id"))
        .fetch_all(&state.db)
        .await?;
    Ok(Json(sensors))
}

/// `GET /api/sensors/:id`
pub async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<Json<Sensor>> {
    sqlx::query_as::<_, Sensor>(&format!("{SENSOR_SELECT} WHERE s.id = $1"))
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound("capteur"))
}

#[derive(Deserialize)]
pub struct DailyQuery {
    days: Option<i32>,
}

/// `GET /api/sensors/:id/daily?days=14` — moyennes journalières des indices (jours en heure de Paris).
pub async fn daily(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Query(q): Query<DailyQuery>,
) -> AppResult<Json<Vec<DailyIndices>>> {
    let days = q.days.unwrap_or(14).clamp(1, 366);
    let exists: Option<(i32,)> = sqlx::query_as("SELECT id FROM sensors WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound("capteur"));
    }
    let rows = sqlx::query_as::<_, DailyIndices>(
        "SELECT (recorded_at AT TIME ZONE 'Europe/Paris')::date AS day,
                count(*) AS recordings,
                avg(aci)::float8 AS aci_avg,
                avg(ndsi)::float8 AS ndsi_avg,
                sum(event_count)::int8 AS events
         FROM recordings
         WHERE sensor_id = $1 AND recorded_at > now() - make_interval(days => $2)
         GROUP BY 1 ORDER BY 1",
    )
    .bind(id)
    .bind(days)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}
