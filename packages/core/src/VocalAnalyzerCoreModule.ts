import { NativeModule, requireNativeModule } from 'expo';

import { VocalAnalyzerCoreModuleEvents } from './VocalAnalyzerCore.types';

declare class VocalAnalyzerCoreModule extends NativeModule<VocalAnalyzerCoreModuleEvents> {
  calculateRms(audioBuffer: Float32Array): number;
}

// This call loads the native module object from the JSI.
export default requireNativeModule<VocalAnalyzerCoreModule>('VocalAnalyzerCore');
