//! Lecture et écriture de fichiers WAV (RIFF).

use std::fmt;

/// Signal audio mono, échantillons entre -1.0 et 1.0.
#[derive(Debug, Clone, PartialEq)]
pub struct Audio {
    pub sample_rate: u32,
    pub samples: Vec<f32>,
}

impl Audio {
    pub fn duration_s(&self) -> f32 {
        if self.sample_rate == 0 {
            return 0.0;
        }
        self.samples.len() as f32 / self.sample_rate as f32
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum WavError {
    /// Le fichier n'est pas un WAV (en-tête RIFF/WAVE absent ou tronqué).
    NotWav,
    /// Format WAV valide mais pas encore pris en charge (ex. 24 bits, flottant).
    Unsupported(String),
}

impl fmt::Display for WavError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WavError::NotWav => write!(f, "le fichier n'est pas un WAV valide"),
            WavError::Unsupported(what) => write!(f, "format WAV non pris en charge : {what}"),
        }
    }
}

impl std::error::Error for WavError {}

fn u16_at(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

/// Lit un fichier WAV PCM 16 bits, mono ou multicanal (les canaux sont moyennés).
pub fn read(bytes: &[u8]) -> Result<Audio, WavError> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(WavError::NotWav);
    }

    let mut pos = 12;
    let mut fmt: Option<(u16, u16, u32, u16)> = None; // (format, canaux, fréquence, bits)
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32_at(bytes, pos + 4).ok_or(WavError::NotWav)? as usize;
        let body = pos + 8;
        match id {
            b"fmt " => {
                fmt = Some((
                    u16_at(bytes, body).ok_or(WavError::NotWav)?,
                    u16_at(bytes, body + 2).ok_or(WavError::NotWav)?,
                    u32_at(bytes, body + 4).ok_or(WavError::NotWav)?,
                    u16_at(bytes, body + 14).ok_or(WavError::NotWav)?,
                ));
            }
            b"data" => {
                let (format, channels, sample_rate, bits) = fmt.ok_or(WavError::NotWav)?;
                // 1 = PCM entier. 3 = flottant et 0xFFFE = extensible : à prendre en charge (RAM-004).
                if format != 1 {
                    return Err(WavError::Unsupported(format!("code de format {format}")));
                }
                // TODO: À implémenter par le développeur (RAM-004) — accepter aussi le PCM 24 et 32 bits
                if bits != 16 {
                    return Err(WavError::Unsupported(format!("{bits} bits")));
                }
                if channels == 0 {
                    return Err(WavError::NotWav);
                }
                let end = (body + size).min(bytes.len());
                let data = &bytes[body..end];
                let frame = 2 * channels as usize;
                let samples = data
                    .chunks_exact(frame)
                    .map(|f| {
                        let sum: f32 = f
                            .as_chunks::<2>()
                            .0
                            .iter()
                            .map(|s| i16::from_le_bytes(*s) as f32 / 32768.0)
                            .sum();
                        sum / channels as f32
                    })
                    .collect();
                return Ok(Audio {
                    sample_rate,
                    samples,
                });
            }
            _ => {}
        }
        pos = body + size + (size % 2); // les blocs sont alignés sur 2 octets
    }
    Err(WavError::NotWav)
}

/// Écrit un WAV PCM 16 bits mono.
pub fn write(audio: &Audio) -> Vec<u8> {
    let data_len = (audio.samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&audio.sample_rate.to_le_bytes());
    out.extend_from_slice(&(audio.sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in &audio.samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_then_read_round_trip() {
        let audio = Audio {
            sample_rate: 16_000,
            samples: vec![0.0, 0.5, -0.5, 0.25],
        };
        let back = read(&write(&audio)).unwrap();
        assert_eq!(back.sample_rate, 16_000);
        for (a, b) in audio.samples.iter().zip(&back.samples) {
            assert!((a - b).abs() < 1e-3);
        }
    }

    #[test]
    fn rejects_non_wav() {
        assert_eq!(read(b"hello world, not a wav"), Err(WavError::NotWav));
    }

    #[test]
    #[ignore = "RAM-004 : PCM 24 bits à prendre en charge"]
    fn reads_24_bit_pcm() {
        // Construire un WAV 24 bits de 3 échantillons et vérifier les valeurs lues.
        todo!("RAM-004")
    }
}
