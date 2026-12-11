//! Indices acoustiques d'écologie du paysage sonore.
//!
//! Les formules et leurs références sont détaillées dans le wiki, page « Indices acoustiques ».

use crate::spectrogram::Spectrogram;

/// Durée des tranches sur lesquelles l'ACI est calculé puis additionné, en secondes.
pub const ACI_CHUNK_S: f32 = 5.0;

/// Bande des sons d'origine biologique (oiseaux, insectes), en Hz.
pub const BIOPHONY_HZ: (f32, f32) = (2_000.0, 8_000.0);
/// Bande des sons d'origine humaine (trafic, machines), en Hz.
pub const ANTHROPHONY_HZ: (f32, f32) = (1_000.0, 2_000.0);

/// Acoustic Complexity Index (Pieretti, Farina & Morri, 2011).
///
/// Pour chaque bande de fréquence et chaque tranche de `chunk_s` secondes, on somme les
/// variations d'intensité d'une trame à l'autre, divisées par l'intensité totale.
/// Un chant d'oiseau (intensité qui varie vite) donne un ACI élevé ; un bruit
/// constant (moteur, vent régulier) donne un ACI faible.
pub fn aci(spectro: &Spectrogram, chunk_s: f32) -> f32 {
    let frames_per_chunk = ((chunk_s / spectro.seconds_per_frame).round() as usize).max(2);
    let mut total = 0.0;
    for chunk in spectro.frames.chunks(frames_per_chunk) {
        if chunk.len() < 2 {
            continue;
        }
        for bin in 0..spectro.bins() {
            let mut diff = 0.0;
            let mut sum = chunk[0][bin];
            for pair in chunk.windows(2) {
                diff += (pair[1][bin] - pair[0][bin]).abs();
                sum += pair[1][bin];
            }
            if sum > 0.0 {
                total += diff / sum;
            }
        }
    }
    total
}

/// Énergie moyenne (densité spectrale de puissance) entre `low` et `high` Hz.
pub fn band_power(spectro: &Spectrogram, low: f32, high: f32) -> f32 {
    let (lo, hi) = (spectro.bin_of(low), spectro.bin_of(high));
    if spectro.frames.is_empty() || hi <= lo {
        return 0.0;
    }
    let sum: f32 = spectro
        .frames
        .iter()
        .flat_map(|f| f[lo..hi].iter())
        .map(|v| v * v)
        .sum();
    sum / spectro.frames.len() as f32
}

/// Normalized Difference Soundscape Index (Kasten et al., 2012) :
/// `(biophonie − anthrophonie) / (biophonie + anthrophonie)`, entre -1 et 1.
pub fn ndsi(spectro: &Spectrogram) -> Option<f32> {
    let _ = spectro;
    // TODO: À implémenter par le développeur (RAM-005) — utiliser band_power sur BIOPHONY_HZ et ANTHROPHONY_HZ,
    // renvoyer None si les deux énergies sont nulles (silence).
    None
}

/// Bioacoustic Index (Boelman et al., 2007) : aire sous la courbe du spectre moyen (en dB)
/// au-dessus de sa valeur minimale, entre 2 et 8 kHz.
pub fn bioacoustic_index(spectro: &Spectrogram) -> Option<f32> {
    let _ = spectro;
    // TODO: À implémenter par le développeur (RAM-011)
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::{self, Habitat, Scene};
    use crate::FFT_SIZE;

    fn spectro_of(scene: &Scene) -> Spectrogram {
        let audio = synth::generate(scene);
        Spectrogram::compute(&audio.samples, audio.sample_rate, FFT_SIZE, FFT_SIZE)
    }

    #[test]
    fn birdsong_is_more_complex_than_traffic() {
        let birds = spectro_of(&Scene::dawn_chorus(1));
        let traffic = spectro_of(&Scene {
            birds_per_minute: 0.0,
            traffic: 0.8,
            ..Scene::dawn_chorus(1)
        });
        assert!(aci(&birds, ACI_CHUNK_S) > aci(&traffic, ACI_CHUNK_S));
    }

    #[test]
    #[ignore = "RAM-005 : NDSI à implémenter"]
    fn ndsi_is_positive_at_dawn_and_negative_by_the_road() {
        let forest = spectro_of(&Scene::for_hour(Habitat::Forest, 6, 7));
        let road = spectro_of(&Scene {
            birds_per_minute: 0.0,
            traffic: 0.9,
            ..Scene::for_hour(Habitat::Park, 8, 7)
        });
        assert!(ndsi(&forest).unwrap() > 0.5);
        assert!(ndsi(&road).unwrap() < 0.0);
    }

    #[test]
    #[ignore = "RAM-011 : Bioacoustic Index à implémenter"]
    fn bioacoustic_index_grows_with_bird_activity() {
        let few = spectro_of(&Scene {
            birds_per_minute: 2.0,
            ..Scene::dawn_chorus(3)
        });
        let many = spectro_of(&Scene {
            birds_per_minute: 30.0,
            ..Scene::dawn_chorus(3)
        });
        assert!(bioacoustic_index(&many).unwrap() > bioacoustic_index(&few).unwrap());
    }
}
