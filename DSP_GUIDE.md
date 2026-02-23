# DSP Principles & Target Parameters

This document describes the mathematical foundations and algorithms used in the Rust core engine for vocal analysis.

## 1. RMS (Root Mean Square)
**Objective:** Evaluation of the overall energy (loudness) of the signal.

**Principle:**
It is the root mean square value of the amplitudes of all samples in the buffer.
$$RMS = \sqrt{\frac{1}{n} \sum_{i=1}^{n} x_i^2}$$
- Each sample is squared (removing negative values and emphasizing peaks).
- The mean value is calculated.
- The square root is taken to return the value to a linear amplitude scale.

---

## 2. Spectral Centroid
**Objective:** Evaluation of the "brightness" or "spectral weight" of the sound. In vocals, it correlates with the dominance of high or low overtones.

**Principle:**
It is the "center of mass" of the frequency spectrum.
$$C = \frac{\sum_{i=0}^{N/2} f[i] \cdot M[i]}{\sum_{i=0}^{N/2} M[i]}$$
Where:
- $f[i]$ — bin frequency.
- $M[i]$ — amplitude (magnitude) of the spectrum in that bin.

**Process:**
1. Apply a **Hamming window** to avoid spectral leakage during FFT.
2. Perform **FFT (Fast Fourier Transform)**.
3. Calculate the weighted average of frequencies, where the magnitude serves as the weight.
*A high centroid indicates a "bright", "ringing" sound (e.g., Belting or head voice).*

---

## 3. MFCC (Mel-frequency cepstral coefficients)
**Objective:** Capturing the "timbral fingerprint." This is the primary feature for any audio ML.

**Principle:**
MFCCs model how the human ear perceives sound (non-linearly by frequency).

**Algorithm Steps:**
1.  **Framing/Windowing**: Splitting the signal into frames.
2.  **FFT**: Transforming into the frequency domain.
3.  **Mel Filterbank**: Grouping frequency bins into 20 (in our implementation) triangular filters distributed across the Mel scale. The Mel scale is "stretched" at low frequencies and "compressed" at high frequencies.
4.  **Log Power**: Taking the logarithm of energy (matches the human perception of loudness).
5.  **DCT (Discrete Cosine Transform)**: Decorrelating features. The result is a set of coefficients where the first few describe the general spectral envelope (timbre).

---

## 4. Why is this important for vocals?
- **RMS**: Allows for filtering out quiet fragments or noise.
- **Spectral Centroid**: Distinguishes "subtone/breathy" (low centroid) from "twang/belting" (high centroid).
- **MFCC**: Enables the neural network to "recognize" larynx position and resonator shapes regardless of the specific note (pitch-invariant).
