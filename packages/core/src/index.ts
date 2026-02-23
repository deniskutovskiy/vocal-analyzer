// Reexport the native module. On web, it will be resolved to VocalAnalyzerCoreModule.web.ts
// and on native platforms to VocalAnalyzerCoreModule.ts
export { default } from './VocalAnalyzerCoreModule';
export * from './VocalAnalyzerCore.types';
