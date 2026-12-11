//! Spectrogramme (transformée de Fourier à court terme).

use crate::fft::{fft, hann, Complex};

/// Amplitudes d'un signal par trame temporelle et par bande de fréquence.
#[derive(Debug, Clone, PartialEq)]
pub struct Spectrogram {
    /// `frames[t][f]` : amplitude de la bande `f` dans la trame `t`.
    pub frames: Vec<Vec<f32>>,
    /// Largeur d'une bande de fréquence, en Hz.
    pub hz_per_bin: f32,
    /// Durée entre deux trames, en secondes.
    pub seconds_per_frame: f32,
}

impl Spectrogram {
    /// Calcule le spectrogramme avec une fenêtre de Hann de `fft_size` échantillons,
    /// décalée de `hop` échantillons à chaque trame.
    pub fn compute(samples: &[f32], sample_rate: u32, fft_size: usize, hop: usize) -> Self {
        assert!(hop > 0, "le pas doit être strictement positif");
        let window = hann(fft_size);
        let mut frames = Vec::new();
        let mut buf = vec![Complex::default(); fft_size];
        let mut start = 0;
        while start + fft_size <= samples.len() {
            for (i, slot) in buf.iter_mut().enumerate() {
                *slot = Complex::new(samples[start + i] * window[i], 0.0);
            }
            fft(&mut buf);
            frames.push(buf[..fft_size / 2].iter().map(|c| c.norm()).collect());
            start += hop;
        }
        Self {
            frames,
            hz_per_bin: sample_rate as f32 / fft_size as f32,
            seconds_per_frame: hop as f32 / sample_rate as f32,
        }
    }

    pub fn bins(&self) -> usize {
        self.frames.first().map_or(0, Vec::len)
    }

    /// Indice de la bande qui contient la fréquence `hz` (borné au nombre de bandes).
    pub fn bin_of(&self, hz: f32) -> usize {
        ((hz / self.hz_per_bin) as usize).min(self.bins())
    }

    /// Image en niveaux de gris (`width` × `height`, une valeur 0–255 par pixel, ligne 0 = aigus),
    /// échelle logarithmique sur `dynamic_db` décibels. Sert à l'affichage dans l'interface.
    pub fn to_image(&self, width: usize, height: usize, dynamic_db: f32) -> Vec<u8> {
        let (t_len, f_len) = (self.frames.len(), self.bins());
        if t_len == 0 || f_len == 0 || width == 0 || height == 0 {
            return vec![0; width * height];
        }
        // Maximum de chaque cellule, pour ne pas rater un chant bref
        let mut cells = vec![0.0f32; width * height];
        for (t, frame) in self.frames.iter().enumerate() {
            let x = t * width / t_len;
            for (f, &v) in frame.iter().enumerate() {
                let y = height - 1 - f * height / f_len;
                let c = &mut cells[y * width + x];
                *c = c.max(v);
            }
        }
        let max = cells.iter().copied().fold(f32::MIN_POSITIVE, f32::max);
        cells
            .iter()
            .map(|&v| {
                let db = 20.0 * (v.max(1e-12) / max).log10();
                (((db + dynamic_db) / dynamic_db).clamp(0.0, 1.0) * 255.0) as u8
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn a_4khz_tone_shows_up_around_4khz() {
        let sr = 16_000;
        let samples: Vec<f32> = (0..sr)
            .map(|i| (2.0 * PI * 4000.0 * i as f32 / sr as f32).sin())
            .collect();
        let s = Spectrogram::compute(&samples, sr as u32, 512, 512);
        let frame = &s.frames[3];
        let peak = (0..frame.len())
            .max_by(|&a, &b| frame[a].total_cmp(&frame[b]))
            .unwrap();
        assert!((peak as f32 * s.hz_per_bin - 4000.0).abs() <= s.hz_per_bin);
    }
}
