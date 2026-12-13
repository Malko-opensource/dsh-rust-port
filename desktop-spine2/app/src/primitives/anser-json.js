// Port of anser 2.3.5 `Anser.ansiToJson(text, {json: true, remove_empty: true})` with inline colors
// (no `use_classes`), the only call ansi.ts makes. anser is MIT licensed (originally ansi_up by @drudru, 2011).
// Reproduces anser's exact chunking: the input splits on every CSI introducer, a non-SGR CSI yields its text
// with no style, and state (colors, decorations) carries across chunks.

const ANSI_COLORS = [
  ['0, 0, 0', '187, 0, 0', '0, 187, 0', '187, 187, 0', '0, 0, 187', '187, 0, 187', '0, 187, 187', '255,255,255'],
  ['85, 85, 85', '255, 85, 85', '0, 255, 0', '255, 255, 85', '85, 85, 255', '255, 85, 255', '85, 255, 255', '255, 255, 255'],
];

let palette;
function paletteColors() {
  if (palette) return palette;
  palette = [];
  for (let i = 0; i < 2; ++i) for (let j = 0; j < 8; ++j) palette.push(ANSI_COLORS[i][j]);
  const levels = [0, 95, 135, 175, 215, 255];
  for (let r = 0; r < 6; ++r) for (let g = 0; g < 6; ++g) for (let b = 0; b < 6; ++b) {
    palette.push(levels[r] + ', ' + levels[g] + ', ' + levels[b]);
  }
  let level = 8;
  for (let i = 0; i < 24; ++i, level += 10) palette.push(level + ', ' + level + ', ' + level);
  return palette;
}

function removeDecoration(state, decoration) {
  const index = state.decorations.indexOf(decoration);
  if (index >= 0) state.decorations.splice(index, 1);
}

function chunkJson(state, text) {
  const result = { content: text, fg: null, bg: null, fg_truecolor: null, bg_truecolor: null, isInverted: false,
    decoration: null, decorations: [], was_processed: false };
  const matches = text.match(/^([!\x3c-\x3f]*)([\d;]*)([\x20-\x2c]*[\x40-\x7e])([\s\S]*)/m);
  if (!matches) return result;
  result.content = matches[4];
  const nums = matches[2].split(';');
  if (matches[1] !== '' || matches[3] !== 'm') return result;
  while (nums.length > 0) {
    const num = parseInt(nums.shift());
    if (isNaN(num) || num === 0) { state.fg = state.bg = null; state.decorations = []; }
    else if (num === 1) state.decorations.push('bold');
    else if (num === 2) state.decorations.push('dim');
    else if (num === 3) state.decorations.push('italic');
    else if (num === 4) state.decorations.push('underline');
    else if (num === 5) state.decorations.push('blink');
    else if (num === 7) state.decorations.push('reverse');
    else if (num === 8) state.decorations.push('hidden');
    else if (num === 9) state.decorations.push('strikethrough');
    else if (num === 21) removeDecoration(state, 'bold');
    else if (num === 22) { removeDecoration(state, 'bold'); removeDecoration(state, 'dim'); }
    else if (num === 23) removeDecoration(state, 'italic');
    else if (num === 24) removeDecoration(state, 'underline');
    else if (num === 25) removeDecoration(state, 'blink');
    else if (num === 27) removeDecoration(state, 'reverse');
    else if (num === 28) removeDecoration(state, 'hidden');
    else if (num === 29) removeDecoration(state, 'strikethrough');
    else if (num === 39) state.fg = null;
    else if (num === 49) state.bg = null;
    else if (num >= 30 && num < 38) state.fg = ANSI_COLORS[0][num % 10];
    else if (num >= 90 && num < 98) state.fg = ANSI_COLORS[1][num % 10];
    else if (num >= 40 && num < 48) state.bg = ANSI_COLORS[0][num % 10];
    else if (num >= 100 && num < 108) state.bg = ANSI_COLORS[1][num % 10];
    else if (num === 38 || num === 48) {
      const foreground = num === 38;
      if (nums.length >= 1) {
        const mode = nums.shift();
        if (mode === '5' && nums.length >= 1) {
          const index = parseInt(nums.shift());
          if (index >= 0 && index <= 255) {
            if (foreground) state.fg = paletteColors()[index]; else state.bg = paletteColors()[index];
          }
        } else if (mode === '2' && nums.length >= 3) {
          const r = parseInt(nums.shift()), g = parseInt(nums.shift()), b = parseInt(nums.shift());
          if (r >= 0 && r <= 255 && g >= 0 && g <= 255 && b >= 0 && b <= 255) {
            const color = r + ', ' + g + ', ' + b;
            if (foreground) state.fg = color; else state.bg = color;
          }
        }
      }
    }
  }
  if (state.fg === null && state.bg === null && state.decorations.length === 0) return result;
  result.fg = state.fg;
  result.bg = state.bg;
  result.fg_truecolor = state.fg_truecolor;
  result.bg_truecolor = state.bg_truecolor;
  result.decorations = state.decorations;
  result.decoration = state.decorations.slice(-1).pop() || null;
  result.was_processed = true;
  return result;
}

function chunk(state, text) {
  const json = chunkJson(state, text);
  // "reverse" swaps the colors, defaulting a missing foreground to white and background to black.
  json.decorations = json.decorations.filter((decoration) => {
    if (decoration !== 'reverse') return true;
    if (!json.fg) json.fg = ANSI_COLORS[0][7];
    if (!json.bg) json.bg = ANSI_COLORS[0][0];
    const fg = json.fg; json.fg = json.bg; json.bg = fg;
    const fgTrue = json.fg_truecolor; json.fg_truecolor = json.bg_truecolor; json.bg_truecolor = fgTrue;
    json.isInverted = true;
    return false;
  });
  return json;
}

/**
 * `Anser.ansiToJson(text, { json: true, remove_empty: true })`.
 * @param {string} text - text whose only escapes are CSI sequences.
 * @returns {{content: string, fg: string|null, bg: string|null, decorations: string[]}[]} non-empty chunks.
 */
export function ansiToJson(text) {
  const state = { fg: null, bg: null, fg_truecolor: null, bg_truecolor: null, decorations: [] };
  const raw = text.split(/\033\[/);
  const first = raw.shift();
  const chunks = raw.map(part => chunk(state, part));
  chunks.unshift({ content: first, fg: null, bg: null, fg_truecolor: null, bg_truecolor: null, isInverted: false,
    decoration: null, decorations: [], was_processed: false });
  return chunks.filter(c => !!c.content);
}
