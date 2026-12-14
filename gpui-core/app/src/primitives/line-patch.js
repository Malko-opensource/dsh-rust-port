// Port of the part of jsdiff 9.0.0 (BSD-3-Clause, https://github.com/kpdecker/jsdiff) that DiffBlock uses:
// `structuredPatch('', '', oldStr, newStr, undefined, undefined, { context, maxEditLength }).hunks`, synchronous,
// with the line tokenizer and the Myers edit-graph search bounded by maxEditLength. Returns undefined when the
// search exceeds maxEditLength, as jsdiff does.

function tokenize(value) {
  const lines = [], parts = value.split(/(\n|\r\n)/);
  if (!parts[parts.length - 1]) parts.pop();
  for (let i = 0; i < parts.length; i++) {
    if (i % 2) lines[lines.length - 1] += parts[i];
    else lines.push(parts[i]);
  }
  return lines;
}

function addToPath(path, added, removed, oldPosInc) {
  const last = path.lastComponent;
  if (last && last.added === added && last.removed === removed) {
    return { oldPos: path.oldPos + oldPosInc,
      lastComponent: { count: last.count + 1, added, removed, previousComponent: last.previousComponent } };
  }
  return { oldPos: path.oldPos + oldPosInc, lastComponent: { count: 1, added, removed, previousComponent: last } };
}

function extractCommon(basePath, newTokens, oldTokens, diagonalPath) {
  const newLen = newTokens.length, oldLen = oldTokens.length;
  let oldPos = basePath.oldPos, newPos = oldPos - diagonalPath, commonCount = 0;
  while (newPos + 1 < newLen && oldPos + 1 < oldLen && oldTokens[oldPos + 1] === newTokens[newPos + 1]) {
    newPos++; oldPos++; commonCount++;
  }
  if (commonCount) basePath.lastComponent = { count: commonCount, previousComponent: basePath.lastComponent, added: false, removed: false };
  basePath.oldPos = oldPos;
  return newPos;
}

function buildValues(lastComponent, newTokens, oldTokens) {
  const components = [];
  while (lastComponent) {
    components.push(lastComponent);
    const next = lastComponent.previousComponent;
    delete lastComponent.previousComponent;
    lastComponent = next;
  }
  components.reverse();
  let newPos = 0, oldPos = 0;
  for (const component of components) {
    if (!component.removed) {
      component.value = newTokens.slice(newPos, newPos + component.count).join('');
      newPos += component.count;
      if (!component.added) oldPos += component.count;
    } else {
      component.value = oldTokens.slice(oldPos, oldPos + component.count).join('');
      oldPos += component.count;
    }
  }
  return components;
}

function diffLines(oldStr, newStr, maxEditLengthOption) {
  const oldTokens = tokenize(oldStr).filter(Boolean), newTokens = tokenize(newStr).filter(Boolean);
  const newLen = newTokens.length, oldLen = oldTokens.length;
  let editLength = 1;
  let maxEditLength = newLen + oldLen;
  if (maxEditLengthOption != null) maxEditLength = Math.min(maxEditLength, maxEditLengthOption);
  const bestPath = [{ oldPos: -1, lastComponent: undefined }];
  let newPos = extractCommon(bestPath[0], newTokens, oldTokens, 0);
  if (bestPath[0].oldPos + 1 >= oldLen && newPos + 1 >= newLen) return buildValues(bestPath[0].lastComponent, newTokens, oldTokens);
  let minDiagonal = -Infinity, maxDiagonal = Infinity;
  const execEditLength = () => {
    for (let diagonalPath = Math.max(minDiagonal, -editLength); diagonalPath <= Math.min(maxDiagonal, editLength); diagonalPath += 2) {
      let basePath;
      const removePath = bestPath[diagonalPath - 1], addPath = bestPath[diagonalPath + 1];
      if (removePath) bestPath[diagonalPath - 1] = undefined;
      let canAdd = false;
      if (addPath) {
        const addPathNewPos = addPath.oldPos - diagonalPath;
        canAdd = addPath && 0 <= addPathNewPos && addPathNewPos < newLen;
      }
      const canRemove = removePath && removePath.oldPos + 1 < oldLen;
      if (!canAdd && !canRemove) { bestPath[diagonalPath] = undefined; continue; }
      if (!canRemove || (canAdd && removePath.oldPos < addPath.oldPos)) basePath = addToPath(addPath, true, false, 0);
      else basePath = addToPath(removePath, false, true, 1);
      newPos = extractCommon(basePath, newTokens, oldTokens, diagonalPath);
      if (basePath.oldPos + 1 >= oldLen && newPos + 1 >= newLen) return buildValues(basePath.lastComponent, newTokens, oldTokens);
      bestPath[diagonalPath] = basePath;
      if (basePath.oldPos + 1 >= oldLen) maxDiagonal = Math.min(maxDiagonal, diagonalPath - 1);
      if (newPos + 1 >= newLen) minDiagonal = Math.max(minDiagonal, diagonalPath + 1);
    }
    editLength++;
  };
  while (editLength <= maxEditLength) {
    const result = execEditLength();
    if (result) return result;
  }
  return undefined;
}

function splitLines(text) {
  const trailing = text.endsWith('\n');
  const result = text.split('\n').map(line => line + '\n');
  if (trailing) result.pop();
  else result.push(result.pop().slice(0, -1));
  return result;
}

/**
 * jsdiff `structuredPatch(...)` reduced to its hunks.
 * @param {string} oldStr
 * @param {string} newStr
 * @param {{context?: number, maxEditLength?: number}} [options]
 * @returns {{hunks: {oldStart:number, oldLines:number, newStart:number, newLines:number, lines:string[]}[]}|undefined}
 */
export function structuredLinePatch(oldStr, newStr, options = {}) {
  const context = options.context === undefined ? 4 : options.context;
  const diff = diffLines(oldStr, newStr, options.maxEditLength);
  if (!diff) return undefined;
  diff.push({ value: '', lines: [] });
  const contextLines = lines => lines.map(entry => ' ' + entry);
  const hunks = [];
  let oldRangeStart = 0, newRangeStart = 0, curRange = [], oldLine = 1, newLine = 1;
  for (let i = 0; i < diff.length; i++) {
    const current = diff[i], lines = current.lines || splitLines(current.value);
    current.lines = lines;
    if (current.added || current.removed) {
      if (!oldRangeStart) {
        const prev = diff[i - 1];
        oldRangeStart = oldLine;
        newRangeStart = newLine;
        if (prev) {
          curRange = context > 0 ? contextLines(prev.lines.slice(-context)) : [];
          oldRangeStart -= curRange.length;
          newRangeStart -= curRange.length;
        }
      }
      for (const line of lines) curRange.push((current.added ? '+' : '-') + line);
      if (current.added) newLine += lines.length; else oldLine += lines.length;
    } else {
      if (oldRangeStart) {
        if (lines.length <= context * 2 && i < diff.length - 2) {
          for (const line of contextLines(lines)) curRange.push(line);
        } else {
          const contextSize = Math.min(lines.length, context);
          for (const line of contextLines(lines.slice(0, contextSize))) curRange.push(line);
          hunks.push({ oldStart: oldRangeStart, oldLines: oldLine - oldRangeStart + contextSize,
            newStart: newRangeStart, newLines: newLine - newRangeStart + contextSize, lines: curRange });
          oldRangeStart = 0; newRangeStart = 0; curRange = [];
        }
      }
      oldLine += lines.length;
      newLine += lines.length;
    }
  }
  for (const hunk of hunks) {
    for (let i = 0; i < hunk.lines.length; i++) {
      if (hunk.lines[i].endsWith('\n')) hunk.lines[i] = hunk.lines[i].slice(0, -1);
      else { hunk.lines.splice(i + 1, 0, '\\ No newline at end of file'); i++; }
    }
  }
  return { hunks };
}
