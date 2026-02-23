package expo.modules.vocalanalyzercore

import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import java.net.URL

class VocalAnalyzerCoreModule : Module() {
  // Each module class must implement the definition function. The definition consists of components
  // that describes the module's functionality and behavior.
  // See https://docs.expo.dev/modules/module-api for more details about available components.
  external fun calculateRms(audioBuffer: FloatArray, length: Int): Float

  override fun definition() = ModuleDefinition {
    Name("VocalAnalyzerCore")

    Function("calculateRms") { audioBuffer: FloatArray ->
      calculateRms(audioBuffer, audioBuffer.size)
    }
  }

  companion object {
    init {
      System.loadLibrary("rust_core")
    }
  }
}
