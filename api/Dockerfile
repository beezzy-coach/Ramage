# Image de développement de l'API (construite depuis la racine du dépôt : voir docker-compose.yml)
FROM rust:1-bookworm
WORKDIR /app
COPY Cargo.toml ./
COPY engine ./engine
COPY api ./api
COPY sensor-sim ./sensor-sim
RUN cargo build -p ramage-api -p ramage-sensor-sim
ENV STORAGE_DIR=/data/recordings
EXPOSE 8000
CMD ["cargo", "run", "-p", "ramage-api"]
