//! API de Ramage.
//!
//! Au démarrage : applique les migrations, injecte les données de démo si la base est vide,
//! puis sert l'API sur le port 8000.

mod config;
mod error;
mod models;
mod routes;
mod seed;
mod storage;

use axum::extract::DefaultBodyLimit;
use axum::routing::get;
use axum::Router;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

/// État partagé entre toutes les routes.
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: config::Config,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,ramage_api=debug".into()),
        )
        .init();

    let config = config::Config::from_env();
    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;
    sqlx::migrate!("./migrations").run(&db).await?;
    tokio::fs::create_dir_all(&config.storage_dir).await?;
    seed::seed_if_empty(&db, &config).await?;

    let cors = CorsLayer::new()
        .allow_origin(config.cors_origin.parse::<axum::http::HeaderValue>()?)
        .allow_methods([axum::http::Method::GET, axum::http::Method::POST])
        .allow_headers([axum::http::header::CONTENT_TYPE]);

    let state = AppState { db, config };
    let app = Router::new()
        .route("/health", get(routes::health::health))
        .nest("/api", routes::router())
        // Un enregistrement de 30 s fait ~1 Mo ; on laisse de la marge pour des fichiers plus longs.
        .layer(DefaultBodyLimit::max(25 * 1024 * 1024))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await?;
    tracing::info!("API Ramage prête sur http://localhost:8000");
    axum::serve(listener, app).await?;
    Ok(())
}
