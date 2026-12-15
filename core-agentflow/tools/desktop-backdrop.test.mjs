import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {desktopWindowContract, instancePath, platformPath, primaryPath} from './desktop-window.mjs';
import {referenceBytes} from './reference-values.mjs';

const read = name => readFileSync(new URL('../' + name, import.meta.url), 'utf8');

function pinned() {
  const {files} = JSON.parse(read('inventory/all-files.json'));
  return new Map([primaryPath, instancePath, platformPath].map(path => [path, referenceBytes({
    path, source: 'upstream/adapters/' + path, gitBlob: files.find(row => row.path === path).blob,
  }).toString()]));
}

test('the Windows primary backdrop is owned by the primary window and follows theme updates', () => {
  const original = pinned();
  const main = original.get(primaryPath);
  assert.doesNotThrow(() => desktopWindowContract(original));
  const replace = (from, to) => {
    assert.ok(main.includes(from), from);
    return () => desktopWindowContract(new Map(original).set(primaryPath, main.replace(from, to)));
  };
  for (const [from, to] of [
    // Creation fill must stay on the Windows primary window only.
    ["...(process.platform === 'win32' && primary ? {\n      backgroundColor",
      "...(process.platform === 'win32' ? {\n      backgroundColor"],
    ['      backgroundColor: chromeFallbackFill(),\n      titleBarStyle', "      backgroundColor: '#000000',\n      titleBarStyle"],
    // The theme listener repaints the same fill and is removed with the window.
    ["if (!window.isDestroyed()) window.setBackgroundColor(chromeFallbackFill())\n    }\n    nativeTheme.on",
      "window.setBackgroundColor(chromeFallbackFill())\n    }\n    nativeTheme.on"],
    ["nativeTheme.on('updated', updateBackground)", "nativeTheme.once('updated', updateBackground)"],
    ["    window.once('closed', () => { nativeTheme.removeListener('updated', updateBackground) })\n", ''],
    ["  if (process.platform === 'win32' && primary) {\n    const updateBackground",
      "  if (process.platform === 'win32') {\n    const updateBackground"],
  ]) assert.throws(replace(from, to), /window|Windows|Expected one/i, from);
});

test('the Rust shell paints the window and WebView2 bases before diagnostics attach and on theme changes', () => {
  const window = read('desktop/src/shell_window.rs');
  const theme = read('desktop/src/shell_theme.rs');
  const palette = read('desktop/src/shell_theme_contract.rs');
  const main = read('upstream/adapters/' + primaryPath);
  const [, dark, light] = main.match(/shouldUseDarkColors \? '(#[0-9a-f]{6})' : '(#[0-9a-f]{6})'/);
  const rgb = hex => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16)).join(', ');
  assert.match(palette, new RegExp(`DARK_FILL: tauri::window::Color = tauri::window::Color\\(${rgb(dark)}, 255\\)`));
  assert.match(palette, new RegExp(`LIGHT_FILL: tauri::window::Color = tauri::window::Color\\(${rgb(light)}, 255\\)`));
  const refresh = window.indexOf('shell_theme::refresh(&window);');
  const attach = window.indexOf('crate::renderer_diagnostics::attach(&main, id, gate)?;');
  assert.ok(refresh > 0 && attach > refresh, 'theme refresh precedes renderer diagnostics');
  assert.match(window, /\.visible\(false\)/);
  assert.match(window, /#\[cfg\(windows\)\]\s*shell_theme::paint_workspace\(&view\);\s*present\(&view, &host\);/);
  assert.match(theme, /window\.set_background_color\(Some\(color\)\)[\s\S]*view\.set_background_color\(Some\(color\)\)/);
  assert.match(theme, /pub\(crate\) fn refresh[\s\S]*paint_workspace\(&view\)/);
  assert.match(read('desktop/src/main.rs'), /WindowEvent::ThemeChanged\(_\)[\s\S]{0,120}shell_theme::refresh\(window\)/);
});
