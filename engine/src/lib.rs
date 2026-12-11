//! # ramage-engine
//!
//! Le moteur d'analyse de Ramage. Il ne dépend d'aucune bibliothèque externe et ne
//! connaît ni la base de données ni le web : il prend des échantillons audio et
//! renvoie des chiffres.
//!
//! ```
//! use ramage_engine::{analyze, synth};
//!
//! let audio = synth::generate(&synth::Scene::dawn_chorus(42));
//! let analysis = analyze(&audio);
//! assert!(analysis.aci > 0.0);
//! ```

pub mod events;
pub mod fft;
pub mod indices;
pub mod spectrogram;
pub mod synth;
pub mod wav;

pub use wav::Audio;

/// Taille de la fenêtre FFT utilisée pour toutes les analyses (en échantillons).
pub const FFT_SIZE: usize = 512;

/// Résultat de l'analyse d'un enregistrement.
#[derive(Debug, Clone, PartialEq)]
pub struct Analysis {
    /// Durée de l'enregistrement, en secondes.
    pub duration_s: f32,
    /// Acoustic Complexity Index (Pieretti et al., 2011). Voir le wiki, page « Indices acoustiques ».
    pub aci: f32,
    /// Normalized Difference Soundscape Index, entre -1 (bruit humain) et 1 (sons naturels).
    /// `None` tant que RAM-005 n'est pas implémenté.
    pub ndsi: Option<f32>,
    /// Bioacoustic Index (Boelman et al., 2007). `None` tant que RAM-011 n'est pas implémenté.
    pub bi: Option<f32>,
    /// Événements sonores détectés dans la bande des chants d'oiseaux.
    pub events: Vec<events::Event>,
}

/// Analyse complète d'un enregistrement.
pub fn analyze(audio: &Audio) -> Analysis {
    let spectro =
        spectrogram::Spectrogram::compute(&audio.samples, audio.sample_rate, FFT_SIZE, FFT_SIZE);
    Analysis {
        duration_s: audio.duration_s(),
        aci: indices::aci(&spectro, indices::ACI_CHUNK_S),
        ndsi: indices::ndsi(&spectro),
        bi: indices::bioacoustic_index(&spectro),
        events: events::detect(&spectro, &events::DetectionParams::default()),
    }
}
