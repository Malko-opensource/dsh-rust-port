// Port of the helpers of client-ui-forge/src/client/review-page/ReviewLabels.tsx.

/** Width the `+N` chip reserves, in pixels, before the chip itself is measured. */
export const CHIP_RESERVE = 36;

/**
 * Count the labels that fit before the chip: every label fits when all of them fit in the line, otherwise the labels
 * that end before the line's width less the chip's.
 * @param {readonly number[]} widths - each label's width with its gap, in order.
 * @param {number} available - the line's width.
 * @param {number} chip - the chip's width with its gap.
 * @returns {number} how many labels show.
 */
export function fittingLabels(widths, available, chip) {
  let used = 0;
  for (const width of widths) used += width;
  if (used <= available) return widths.length;
  let shown = 0;
  used = 0;
  for (const width of widths) {
    if (used + width + chip > available) break;
    used += width;
    shown += 1;
  }
  return shown;
}

/**
 * The label colors as the host sets them, with readable text over light and dark fills.
 * @param {string | null} color
 * @returns {string | undefined} the inline style.
 */
export function labelStyle(color) {
  if (color === null || !/^[0-9a-f]{6}$/i.test(color)) return undefined;
  const value = Number.parseInt(color, 16);
  const luminance = (0.299 * (value >> 16) + 0.587 * ((value >> 8) & 0xff) + 0.114 * (value & 0xff)) / 255;
  return `background: #${color}; color: ${luminance > 0.6 ? '#1f2328' : '#ffffff'}; border-color: transparent`;
}
