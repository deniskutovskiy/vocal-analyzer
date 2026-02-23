import { registerWebModule, NativeModule } from 'expo';

import { VocalAnalyzerCoreModuleEvents } from './VocalAnalyzerCore.types';

class VocalAnalyzerCoreModule extends NativeModule<VocalAnalyzerCoreModuleEvents> {
  calculateRms(audioBuffer: Float32Array): number {
    if (audioBuffer.length === 0) return 0;
    let sum = 0;
    for (let i = 0; i < audioBuffer.length; i++) {
      sum += audioBuffer[i] * audioBuffer[i];
    }
    return Math.sqrt(sum / audioBuffer.length);
  }

  calculateSpectralCentroid(audioBuffer: Float32Array, sampleRate: number): number {
    // Basic JS implementation (simplified centroid without FFT for now, just for parity)
    return 1000.0; // Placeholder
  }

  calculateMfcc(audioBuffer: Float32Array, sampleRate: number, numCoeffs: number): number[] {
    return Array(numCoeffs).fill(0);
  }
}

export default registerWebModule(VocalAnalyzerCoreModule, 'VocalAnalyzerCore');
