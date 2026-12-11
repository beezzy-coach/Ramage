-- Schéma initial de Ramage. Toute évolution passe par un NOUVEAU fichier de migration (jamais modifier celui-ci).

CREATE TABLE sensors (
    id           SERIAL PRIMARY KEY,
    name         TEXT             NOT NULL,
    habitat      TEXT             NOT NULL CHECK (habitat IN ('forest', 'park', 'garden')),
    latitude     DOUBLE PRECISION NOT NULL,
    longitude    DOUBLE PRECISION NOT NULL,
    installed_at TIMESTAMPTZ      NOT NULL DEFAULT now()
);

CREATE TABLE recordings (
    id          BIGSERIAL PRIMARY KEY,
    sensor_id   INTEGER     NOT NULL REFERENCES sensors (id) ON DELETE CASCADE,
    recorded_at TIMESTAMPTZ NOT NULL,
    duration_s  REAL        NOT NULL,
    aci         REAL        NOT NULL,
    ndsi        REAL,
    bi          REAL,
    event_count INTEGER     NOT NULL DEFAULT 0,
    -- Chemin du fichier WAV dans STORAGE_DIR ; NULL quand le son n'est pas conservé (données de démo anciennes).
    file_path   TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX recordings_sensor_time ON recordings (sensor_id, recorded_at DESC);

CREATE TABLE sound_events (
    id           BIGSERIAL PRIMARY KEY,
    recording_id BIGINT  NOT NULL REFERENCES recordings (id) ON DELETE CASCADE,
    start_s      REAL    NOT NULL,
    end_s        REAL    NOT NULL,
    peak_hz      REAL    NOT NULL
);

CREATE INDEX sound_events_recording ON sound_events (recording_id);
