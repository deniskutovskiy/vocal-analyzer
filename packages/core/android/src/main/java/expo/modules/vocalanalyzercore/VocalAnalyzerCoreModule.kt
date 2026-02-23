package expo.modules.vocalanalyzercore

import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import java.net.URL

class VocalAnalyzerCoreModule : Module() {
  // Each module class must implement the definition function. The definition consists of components
  // that describes the module's functionality and behavior.
  // See https://docs.expo.dev/modules/module-api for more details about available components.
  external fun calculateRms(audioBuffer: FloatArray, length: Int): Float
  external fun calculateSpectralCentroid(audioBuffer: FloatArray, length: Int, sampleRate: Float): Float
  external fun calculateMfcc(audioBuffer: FloatArray, length: Int, sampleRate: Float, numCoeffs: Int): FloatArray

  override fun definition() = ModuleDefinition {
    Name("VocalAnalyzerCore")

    Function("calculateRms") { audioBuffer: FloatArray ->
      calculateRms(audioBuffer, audioBuffer.size)
    }

    Function("calculateSpectralCentroid") { audioBuffer: FloatArray, sampleRate: Float ->
      calculateSpectralCentroid(audioBuffer, audioBuffer.size, sampleRate)
    }

    Function("calculateMfcc") { audioBuffer: FloatArray, sampleRate: Float, numCoeffs: Int ->
      calculateMfcc(audioBuffer, audioBuffer.size, sampleRate, numCoeffs)
    }
  }

  companion object {
    init {
      System.loadLibrary("rust_core")
    }
  }
}
