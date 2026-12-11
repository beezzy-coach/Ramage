pub mod health;
pub mod recordings;
pub mod sensors;

use crate::AppState;
use axum::routing::get;
use axum::Router;

/// Routes montées sous `/api`. La liste complète est documentée dans le wiki, page « Architecture ».
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/sensors", get(sensors::list))
        .route("/sensors/:id", get(sensors::get_one))
        .route("/sensors/:id/daily", get(sensors::daily))
        // TODO: À implémenter par le développeur (RAM-008) — GET /sensors/:id/hourly (profil moyen par heure)
        .route(
            "/recordings",
            get(recordings::list).post(recordings::create),
        )
        .route("/recordings/:id", get(recordings::get_one))
        .route("/recordings/:id/audio", get(recordings::audio))
        .route("/recordings/:id/spectrogram", get(recordings::spectrogram))
}
