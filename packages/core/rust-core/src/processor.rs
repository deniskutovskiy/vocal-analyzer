use rustfft::{num_complex::Complex, FftPlanner};

pub struct AudioProcessor {
    sample_rate: f32,
    fft_size: usize,
}

impl AudioProcessor {
    pub fn new(sample_rate: f32, fft_size: usize) -> Self {
        Self {
            sample_rate,
            fft_size,
        }
    }

    /// Computes the Spectral Centroid of the given audio buffer.
    /// The Spectral Centroid is a measure of the "center of mass" of the spectrum,
    /// which correlates with the perceived "brightness" of a sound.
    pub fn calculate_spectral_centroid(&self, audio_buffer: &[f32]) -> f32 {
        if audio_buffer.is_empty() {
            return 0.0;
        }

        // 1. Apply Hamming window (optional but recommended for FFT)
        let windowed_buffer: Vec<f32> = audio_buffer
            .iter()
            .enumerate()
            .map(|(i, &sample)| {
                let alpha = 0.54;
                let beta = 0.46;
                let window = alpha
                    - beta
                        * (2.0 * std::f32::consts::PI * i as f32 / (audio_buffer.len() - 1) as f32)
                            .cos();
                sample * window
            })
            .collect();

        // 2. FFT
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(self.fft_size);

        let mut buffer: Vec<Complex<f32>> = windowed_buffer
            .iter()
            .take(self.fft_size)
            .map(|&s| Complex { re: s, im: 0.0 })
            .collect();

        // Pad with zeros if necessary
        while buffer.len() < self.fft_size {
            buffer.push(Complex { re: 0.0, im: 0.0 });
        }

        fft.process(&mut buffer);

        // 3. Magnitude Spectrum (take only the first half)
        let n_half = self.fft_size / 2;
        let magnitudes: Vec<f32> = buffer.iter().take(n_half).map(|c| c.norm()).collect();

        // 4. Calculate Centroid
        let mut weighted_sum = 0.0;
        let mut total_magnitude = 0.0;

        for (i, &mag) in magnitudes.iter().enumerate() {
            let freq = i as f32 * self.sample_rate / self.fft_size as f32;
            weighted_sum += freq * mag;
            total_magnitude += mag;
        }

        if total_magnitude > 0.0 {
            weighted_sum / total_magnitude
        } else {
            0.0
        }
    }

    /// Calculates MFCC coefficients for the given audio buffer.
    pub fn calculate_mfcc(&self, audio_buffer: &[f32], num_coeffs: usize) -> Vec<f32> {
        let n_fft = self.fft_size;
        let n_half = n_fft / 2;

        // 1. FFT Magnitude
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(n_fft);
        let mut buffer: Vec<Complex<f32>> = audio_buffer
            .iter()
            .take(n_fft)
            .map(|&s| Complex { re: s, im: 0.0 })
            .collect();
        while buffer.len() < n_fft {
            buffer.push(Complex { re: 0.0, im: 0.0 });
        }
        fft.process(&mut buffer);
        let magnitudes: Vec<f32> = buffer.iter().take(n_half).map(|c| c.norm()).collect();

        // 2. Mel Filterbank (simplified: 20 filters)
        let num_filters = 20;
        let mel_energies = self.apply_mel_filterbank(&magnitudes, num_filters);

        // 3. Log Energy
        let log_mel_energies: Vec<f32> =
            mel_energies.iter().map(|&e| (e.max(1e-10)).ln()).collect();

        // 4. DCT-II
        self.dct_2(&log_mel_energies, num_coeffs)
    }

    fn apply_mel_filterbank(&self, magnitudes: &[f32], num_filters: usize) -> Vec<f32> {
        let n_half = magnitudes.len();
        let min_mel = 0.0;
        let max_mel = 2595.0 * (1.0 + (self.sample_rate / 2.0) / 700.0).log10();

        let mel_points: Vec<f32> = (0..num_filters + 2)
            .map(|i| min_mel + i as f32 * (max_mel - min_mel) / (num_filters + 1) as f32)
            .collect();

        let freq_points: Vec<f32> = mel_points
            .iter()
            .map(|&m| 700.0 * (10.0f32.powf(m / 2595.0) - 1.0))
            .collect();

        let bin_points: Vec<usize> = freq_points
            .iter()
            .map(|&f| (f * self.fft_size as f32 / self.sample_rate).floor() as usize)
            .collect();

        let mut energies = vec![0.0; num_filters];
        for i in 0..num_filters {
            for j in bin_points[i]..bin_points[i + 1] {
                let weight =
                    (j - bin_points[i]) as f32 / (bin_points[i + 1] - bin_points[i]) as f32;
                energies[i] += magnitudes[j] * weight;
            }
            for j in bin_points[i + 1]..bin_points[i + 2] {
                let weight =
                    (bin_points[i + 2] - j) as f32 / (bin_points[i + 2] - bin_points[i + 1]) as f32;
                energies[i] += magnitudes[j.min(n_half - 1)] * weight;
            }
        }
        energies
    }

    fn dct_2(&self, data: &[f32], num_coeffs: usize) -> Vec<f32> {
        let n = data.len();
        let mut coeffs = vec![0.0; num_coeffs];
        for k in 0..num_coeffs {
            let mut sum = 0.0;
            for (i, &val) in data.iter().enumerate() {
                sum += val * (std::f32::consts::PI * k as f32 * (i as f32 + 0.5) / n as f32).cos();
            }
            coeffs[k] = sum;
        }
        coeffs
    }
}
