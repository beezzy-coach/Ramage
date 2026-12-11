//! Transformée de Fourier rapide (radix 2, itérative, en place).

use std::f32::consts::PI;

/// Nombre complexe minimal, suffisant pour la FFT.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Complex {
    pub re: f32,
    pub im: f32,
}

impl Complex {
    pub fn new(re: f32, im: f32) -> Self {
        Self { re, im }
    }

    pub fn norm(self) -> f32 {
        (self.re * self.re + self.im * self.im).sqrt()
    }
}

/// FFT en place. La longueur de `buf` doit être une puissance de deux.
///
/// ```
/// use ramage_engine::fft::{fft, Complex};
/// let mut buf = vec![Complex::new(1.0, 0.0); 8];
/// fft(&mut buf);
/// assert!((buf[0].re - 8.0).abs() < 1e-5);
/// assert!(buf[1].norm() < 1e-5);
/// ```
pub fn fft(buf: &mut [Complex]) {
    let n = buf.len();
    assert!(
        n.is_power_of_two(),
        "la taille de la FFT doit être une puissance de deux"
    );
    if n <= 1 {
        return;
    }

    // Permutation par inversion des bits
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if j > i {
            buf.swap(i, j);
        }
    }

    // Papillons
    let mut len = 2;
    while len <= n {
        let angle = -2.0 * PI / len as f32;
        let (w_re, w_im) = (angle.cos(), angle.sin());
        for start in (0..n).step_by(len) {
            let (mut cur_re, mut cur_im) = (1.0f32, 0.0f32);
            for k in 0..len / 2 {
                let a = buf[start + k];
                let b = buf[start + k + len / 2];
                let t = Complex::new(b.re * cur_re - b.im * cur_im, b.re * cur_im + b.im * cur_re);
                buf[start + k] = Complex::new(a.re + t.re, a.im + t.im);
                buf[start + k + len / 2] = Complex::new(a.re - t.re, a.im - t.im);
                let next_re = cur_re * w_re - cur_im * w_im;
                cur_im = cur_re * w_im + cur_im * w_re;
                cur_re = next_re;
            }
        }
        len <<= 1;
    }
}

/// Fenêtre de Hann de taille `n`.
pub fn hann(n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f32 / n as f32).cos())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pure_sine_peaks_at_its_bin() {
        let n = 256;
        let bin = 10;
        let mut buf: Vec<Complex> = (0..n)
            .map(|i| Complex::new((2.0 * PI * bin as f32 * i as f32 / n as f32).sin(), 0.0))
            .collect();
        fft(&mut buf);
        let peak = (0..n / 2)
            .max_by(|&a, &b| buf[a].norm().total_cmp(&buf[b].norm()))
            .unwrap();
        assert_eq!(peak, bin);
    }
}
