import {prepareEditorPackages} from '../tools/prepare-spreadsheet.mjs';
import {brandFontLicense} from './brand-font-license.mjs';
import {spreadsheetResources} from './spreadsheet-resources.mjs';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { documentPdfResources } from './pdf-resources.mjs';

prepareEditorPackages(fileURLToPath(new URL('../',import.meta.url)));

export default defineConfig({
  plugins: [svelte(), brandFontLicense(), documentPdfResources(), ...spreadsheetResources()],
  clearScreen: false,
  build: {
    rolldownOptions: {
      input: {
        notice: fileURLToPath(new URL('./background-notice.html', import.meta.url)),
        welcome: fileURLToPath(new URL('./welcome.html', import.meta.url)),
        'mandatory-update': fileURLToPath(new URL('./mandatory-update.html', import.meta.url)),
        index: fileURLToPath(new URL('./index.html', import.meta.url)),
        'sidebar-browser': fileURLToPath(new URL('./src/sidebar-browser-entry.js', import.meta.url))
      },
      preserveEntrySignatures: 'strict',
      output: {
        entryFileNames: chunk => chunk.name === 'sidebar-browser' ? 'plugins/sidebar-browser.js' : 'assets/[name]-[hash].js',
        codeSplitting: {groups: [{name:'theme-styles',test:/[/\\]ui-theme[/\\]src[/\\]client[/\\]theme-style-record\.js$/}]}
      }
    }
  }
});
