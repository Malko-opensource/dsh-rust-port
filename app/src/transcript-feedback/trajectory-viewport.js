// TrajectoryTable.tsx owns these thresholds. The record projection owns row heights.
export const BOTTOM_FOLLOW_THRESHOLD_PX = 2;
export const OLDER_LOAD_THRESHOLD_PX = 48;
export const HISTORY_LOAD_ROW_HEIGHT_PX = 30;
export const VIRTUALIZATION_THRESHOLD = 100;
export const VIRTUAL_OVERSCAN_ROWS = 12;
export const VIRTUAL_INITIAL_VIEWPORT_HEIGHT_PX = 600;

export function stableStructure() {
  let previous = [];
  return rows => {
    if (rows.length === previous.length && rows.every((row, i) =>
      row.key === previous[i].recordKey && row.height === previous[i].height)) return previous;
    const occurrences = new Map();
    previous = rows.map(row => {
      const count = occurrences.get(row.key) ?? 0;
      occurrences.set(row.key, count + 1);
      return {recordKey:row.key, key:count ? row.key + '\0occurrence\0' + count : row.key, height:row.height};
    });
    return previous;
  };
}
