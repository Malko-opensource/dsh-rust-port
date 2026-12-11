import {settingsViewModule} from './settings-views.mjs';

export const languageRowSource = 'packages/client/locale/src/client/LanguageRow.tsx';
export const languageRowTarget = 'app/src/settings-views/LanguageRow/LanguageRow.svelte';

export function languageRow(source) {
  const {output, hasPublicTypes} = settingsViewModule(languageRowSource, source, {
    styles: new Set([languageRowSource.replace('.tsx', '.module.css')]),
    icons: new Set(['IconChevronDownOutlineRegular']),
  });
  const view = output.get(languageRowTarget);
  if (!hasPublicTypes || !view) throw Error('Missing LanguageRow view or public props');

  const annotations = [
    ['<script>', `<script lang="ts">
import type { LanguageRowComponentProps } from "../../client-types/packages/client/locale/src/client/index.js";`],
    ['} = $props();', '}: LanguageRowComponentProps = $props();'],
    ['function setOpen(next)', 'function setOpen(next: boolean | ((value: boolean) => boolean))'],
    ['onSelect={(id) =>', 'onSelect={(id: string) =>'],
  ];
  return annotations.reduce((code, [needle, replacement]) => {
    if (code.split(needle).length !== 2) throw Error('Changed LanguageRow contract: ' + needle);
    return code.replace(needle, () => replacement);
  }, view);
}
