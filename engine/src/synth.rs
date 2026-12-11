//! Paysages sonores de synthèse : chants d'oiseaux, trafic, bruit de fond.
//!
//! Ils servent aux tests, aux données de démonstration et au simulateur de capteurs :
//! personne n'a besoin d'un vrai micro pour contribuer. Le générateur est déterministe
//! (même graine ⇒ même son).

use crate::wav::Audio;
use std::f32::consts::PI;

/// Fréquence d'échantillonnage des enregistrements de Ramage, en Hz.
pub const SAMPLE_RATE: u32 = 16_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Habitat {
    Forest,
    Park,
    Garden,
}

impl Habitat {
    pub fn as_str(self) -> &'static str {
        match self {
            Habitat::Forest => "forest",
            Habitat::Park => "park",
            Habitat::Garden => "garden",
        }
    }
}

/// Description d'un paysage sonore à générer.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub seconds: f32,
    pub sample_rate: u32,
    /// Nombre moyen de chants par minute.
    pub birds_per_minute: f32,
    /// Niveau du trafic routier, de 0 (aucun) à 1 (bord de route).
    pub traffic: f32,
    /// Niveau du bruit de fond (vent, feuillage), de 0 à 1.
    pub background: f32,
    pub seed: u64,
}

impl Scene {
    /// Chœur de l'aube en forêt, 30 secondes.
    pub fn dawn_chorus(seed: u64) -> Self {
        Self {
            seconds: 30.0,
            sample_rate: SAMPLE_RATE,
            birds_per_minute: 24.0,
            traffic: 0.05,
            background: 0.02,
            seed,
        }
    }

    /// Paysage typique d'un habitat à une heure donnée (0–23) : beaucoup d'oiseaux à l'aube,
    /// un peu en soirée, presque rien la nuit ; du trafic aux heures de pointe en ville.
    pub fn for_hour(habitat: Habitat, hour: u32, seed: u64) -> Self {
        let dawn = (-((hour as f32 - 6.5).powi(2)) / 4.0).exp();
        let dusk = 0.4 * (-((hour as f32 - 19.5).powi(2)) / 3.0).exp();
        let day = if (8..=18).contains(&hour) { 0.15 } else { 0.0 };
        let birdiness = match habitat {
            Habitat::Forest => 1.0,
            Habitat::Park => 0.6,
            Habitat::Garden => 0.45,
        };
        let rush = if (7..=9).contains(&hour) || (17..=19).contains(&hour) {
            1.0
        } else if (6..=22).contains(&hour) {
            0.5
        } else {
            0.1
        };
        let urban = match habitat {
            Habitat::Forest => 0.05,
            Habitat::Park => 0.5,
            Habitat::Garden => 0.3,
        };
        Self {
            seconds: 30.0,
            sample_rate: SAMPLE_RATE,
            birds_per_minute: 30.0 * birdiness * (dawn + dusk + day),
            traffic: urban * rush,
            background: 0.02,
            seed,
        }
    }
}

/// Générateur pseudo-aléatoire minimal (xorshift), déterministe et sans dépendance.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// Nombre uniforme dans [0, 1[.
    fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }
}

/// Génère le paysage sonore décrit par `scene`.
pub fn generate(scene: &Scene) -> Audio {
    let sr = scene.sample_rate as f32;
    let n = (scene.seconds * sr) as usize;
    let mut rng = Rng::new(scene.seed);
    let mut out = vec![0.0f32; n];

    // Bruit de fond : bruit blanc léger
    for s in out.iter_mut() {
        *s += scene.background * rng.range(-1.0, 1.0);
    }

    // Trafic : bruit filtré passe-bas (grave) + ronflement de moteur
    if scene.traffic > 0.0 {
        let mut low = 0.0f32;
        let alpha = 0.05; // filtre passe-bas à un pôle
        for (i, s) in out.iter_mut().enumerate() {
            low += alpha * (rng.range(-1.0, 1.0) - low);
            let t = i as f32 / sr;
            let hum = (2.0 * PI * 110.0 * t).sin() + 0.5 * (2.0 * PI * 1_400.0 * t).sin() * 0.3;
            *s += scene.traffic * (2.5 * low + 0.08 * hum);
        }
    }

    // Oiseaux : chants faits de 2 à 6 syllabes glissées entre 2 et 8 kHz
    let songs = (scene.birds_per_minute * scene.seconds / 60.0).round() as usize;
    for _ in 0..songs {
        let start = rng.range(0.0, (scene.seconds - 1.5).max(0.0));
        let base = rng.range(2_500.0, 6_500.0);
        let sweep = rng.range(-1_500.0, 1_500.0);
        let amp = rng.range(0.15, 0.45);
        let syllables = 2 + (rng.unit() * 5.0) as usize;
        let syl_len = rng.range(0.06, 0.18);
        let gap = rng.range(0.03, 0.08);
        for k in 0..syllables {
            let t0 = start + k as f32 * (syl_len + gap);
            let i0 = (t0 * sr) as usize;
            let len = (syl_len * sr) as usize;
            let mut phase = 0.0f32;
            for j in 0..len {
                let i = i0 + j;
                if i >= n {
                    break;
                }
                let x = j as f32 / len as f32;
                let freq = (base + sweep * x).clamp(1_500.0, 7_800.0);
                phase += 2.0 * PI * freq / sr;
                let envelope = (PI * x).sin();
                out[i] += amp * envelope * phase.sin();
            }
        }
    }

    for s in out.iter_mut() {
        *s = s.clamp(-1.0, 1.0);
    }
    Audio {
        sample_rate: scene.sample_rate,
        samples: out,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sound() {
        assert_eq!(
            generate(&Scene::dawn_chorus(9)),
            generate(&Scene::dawn_chorus(9))
        );
        assert_ne!(
            generate(&Scene::dawn_chorus(9)),
            generate(&Scene::dawn_chorus(10))
        );
    }

    #[test]
    fn forest_dawn_has_more_birds_than_night() {
        assert!(
            Scene::for_hour(Habitat::Forest, 6, 1).birds_per_minute
                > 10.0 * Scene::for_hour(Habitat::Forest, 2, 1).birds_per_minute
        );
    }
}
