//! Détection d'événements sonores (chants, cris) dans une bande de fréquence.

use crate::spectrogram::Spectrogram;

/// Un événement sonore détecté.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub start_s: f32,
    pub end_s: f32,
    /// Fréquence la plus intense de l'événement, en Hz.
    pub peak_hz: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DetectionParams {
    pub min_hz: f32,
    pub max_hz: f32,
    /// Seuil au-dessus du bruit de fond (médiane), en dB.
    pub threshold_db: f32,
    /// Durée minimale d'un événement, en secondes (utilisée par RAM-006).
    pub min_duration_s: f32,
    /// Silence maximal à l'intérieur d'un même événement, en secondes (utilisé par RAM-006).
    pub max_gap_s: f32,
}

impl Default for DetectionParams {
    fn default() -> Self {
        Self {
            min_hz: 2_000.0,
            max_hz: 8_000.0,
            threshold_db: 10.0,
            min_duration_s: 0.05,
            max_gap_s: 0.1,
        }
    }
}

/// Détecte les trames dont l'énergie dans la bande dépasse le bruit de fond de `threshold_db`,
/// et regroupe les trames consécutives en événements.
pub fn detect(spectro: &Spectrogram, params: &DetectionParams) -> Vec<Event> {
    let (lo, hi) = (spectro.bin_of(params.min_hz), spectro.bin_of(params.max_hz));
    if spectro.frames.is_empty() || hi <= lo {
        return Vec::new();
    }
    let energy_db: Vec<f32> = spectro
        .frames
        .iter()
        .map(|f| {
            10.0 * f[lo..hi]
                .iter()
                .map(|v| v * v)
                .sum::<f32>()
                .max(1e-12)
                .log10()
        })
        .collect();
    let mut sorted = energy_db.clone();
    sorted.sort_by(f32::total_cmp);
    let floor = sorted[sorted.len() / 2];

    let mut events = Vec::new();
    let mut current: Option<(usize, usize)> = None;
    for (t, &e) in energy_db.iter().enumerate() {
        let active = e > floor + params.threshold_db;
        current = match (current, active) {
            (None, true) => Some((t, t)),
            (Some((s, _)), true) => Some((s, t)),
            (Some(span), false) => {
                events.push(to_event(spectro, span, lo, hi));
                None
            }
            (None, false) => None,
        };
    }
    if let Some(span) = current {
        events.push(to_event(spectro, span, lo, hi));
    }
    // TODO: À implémenter par le développeur (RAM-006) — fusionner les événements séparés de moins de
    // params.max_gap_s et supprimer ceux plus courts que params.min_duration_s.
    events
}

fn to_event(spectro: &Spectrogram, (start, end): (usize, usize), lo: usize, hi: usize) -> Event {
    let mut best = (lo, 0.0f32);
    for frame in &spectro.frames[start..=end] {
        for (bin, &v) in frame.iter().enumerate().take(hi).skip(lo) {
            if v > best.1 {
                best = (bin, v);
            }
        }
    }
    Event {
        start_s: start as f32 * spectro.seconds_per_frame,
        end_s: (end + 1) as f32 * spectro.seconds_per_frame,
        peak_hz: (best.0 as f32 + 0.5) * spectro.hz_per_bin,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::{self, Scene};
    use crate::FFT_SIZE;

    #[test]
    fn finds_birds_but_not_in_silence() {
        let birds = synth::generate(&Scene::dawn_chorus(5));
        let s = Spectrogram::compute(&birds.samples, birds.sample_rate, FFT_SIZE, FFT_SIZE);
        let found = detect(&s, &DetectionParams::default());
        assert!(!found.is_empty());
        assert!(found
            .iter()
            .all(|e| (2_000.0..=8_000.0).contains(&e.peak_hz)));

        let quiet = synth::generate(&Scene {
            birds_per_minute: 0.0,
            traffic: 0.0,
            ..Scene::dawn_chorus(5)
        });
        let s = Spectrogram::compute(&quiet.samples, quiet.sample_rate, FFT_SIZE, FFT_SIZE);
        assert!(detect(&s, &DetectionParams::default()).len() < 5);
    }

    #[test]
    #[ignore = "RAM-006 : fusion et durée minimale des événements"]
    fn merges_syllables_of_the_same_song() {
        // Deux trames actives séparées d'une seule trame silencieuse (32 ms < max_gap_s) ⇒ un seul événement.
        todo!("RAM-006")
    }
}
