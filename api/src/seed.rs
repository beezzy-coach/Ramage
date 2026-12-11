//! Données de démonstration : 5 capteurs fictifs et `SEED_DAYS` jours d'enregistrements de synthèse.
//!
//! Seuls les enregistrements des dernières 24 heures gardent leur fichier audio (écoute et
//! spectrogramme) ; les plus anciens n'ont que leurs indices, pour garder une base légère.

use crate::config::Config;
use crate::routes::recordings::insert_recording;
use crate::AppState;
use chrono::{Duration, DurationRound, Timelike, Utc};
use ramage_engine::synth::{self, Habitat, Scene};
use ramage_engine::{analyze, wav};
use sqlx::PgPool;

/// Capteurs de démo. L'habitat suit la règle du simulateur (sensor-sim) : id % 3 = 1 forêt, 2 parc, 0 jardin.
const DEMO_SENSORS: [(&str, Habitat, f64, f64); 5] = [
    ("Bois de la Ramée", Habitat::Forest, 43.6107, 1.3537),
    ("Parc des Tilleuls", Habitat::Park, 43.6047, 1.4442),
    ("Jardin partagé des Lilas", Habitat::Garden, 43.5872, 1.4561),
    ("Coteau des Chênes", Habitat::Forest, 43.5538, 1.4985),
    ("Square du Moulin", Habitat::Park, 43.6235, 1.4207),
];

/// Un enregistrement toutes les `STEP_HOURS` heures dans l'historique de démo.
const STEP_HOURS: i64 = 2;

pub async fn seed_if_empty(db: &PgPool, config: &Config) -> Result<(), Box<dyn std::error::Error>> {
    let (count,): (i64,) = sqlx::query_as("SELECT count(*) FROM sensors")
        .fetch_one(db)
        .await?;
    if count > 0 {
        return Ok(());
    }
    tracing::info!(
        "Base vide : génération de {} jours de données de démo (environ une minute)…",
        config.seed_days
    );

    let state = AppState {
        db: db.clone(),
        config: config.clone(),
    };
    let now = Utc::now().duration_trunc(Duration::hours(1))?;
    for (name, habitat, lat, lon) in DEMO_SENSORS {
        let (sensor_id,): (i32,) = sqlx::query_as(
            "INSERT INTO sensors (name, habitat, latitude, longitude, installed_at) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(name)
        .bind(habitat.as_str())
        .bind(lat)
        .bind(lon)
        .bind(now - Duration::days(config.seed_days))
        .fetch_one(db)
        .await?;

        let steps = config.seed_days * 24 / STEP_HOURS;
        for k in (0..steps).rev() {
            let at = now - Duration::hours(k * STEP_HOURS);
            let keep_audio = k * STEP_HOURS < 24;
            let seed = at.timestamp() as u64 ^ sensor_id as u64;
            // Heure locale approximative (Paris, UTC+1) pour le rythme jour / nuit des oiseaux
            let hour = (at.hour() + 1) % 24;
            let (analysis, bytes) = tokio::task::spawn_blocking(move || {
                let audio = synth::generate(&Scene::for_hour(habitat, hour, seed));
                let bytes = keep_audio.then(|| wav::write(&audio));
                (analyze(&audio), bytes)
            })
            .await?;
            insert_recording(&state, sensor_id, at, &analysis, bytes.as_deref())
                .await
                .map_err(|e| format!("seed : {e:?}"))?;
        }
        tracing::info!("  ✔ {name}");
    }
    Ok(())
}
