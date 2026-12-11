import { installThemeStyles } from './ported/packages/client/ui-theme/src/client/install-theme-styles.js';
import { themeStyles } from './ported/packages/client/ui-theme/src/client/theme-style-record.js';
import type { RendererModules } from './renderer-modules.js';

export function mountTheme(modules: RendererModules, installFallbackHairline = true): () => void {
  const releaseRecord = modules.register(themeStyles);
  if (!installFallbackHairline) return releaseRecord;
  let releaseEffect: (() => void) | undefined;
  try {
    installThemeStyles({ effect(start: () => () => void) { releaseEffect = start(); } });
  } catch (error) {
    releaseRecord();
    throw error;
  }
  return () => { try { releaseEffect?.(); } finally { releaseRecord(); } };
}
