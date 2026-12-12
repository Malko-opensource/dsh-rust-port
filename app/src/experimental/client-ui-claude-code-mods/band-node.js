// Attribute mapping of the Node renderer in client-ui-claude-code-mods/src/client/Band.tsx: Claude Code `Text` and `Box`
// props to data attributes and inline style. React renders a `true` data attribute as "true" and drops undefined.

/** The terminal color names Claude Code's `Text` and `Box` accept; the stylesheet maps each to a theme token. */
const COLORS = new Set(['yellow', 'red', 'green', 'cyan', 'blue', 'magenta', 'gray', 'grey', 'white', 'black']);

function colorOf(value) {
  if (typeof value !== 'string' || !COLORS.has(value)) return undefined;
  return value === 'grey' ? 'gray' : value;
}

function flag(value) {
  return value === true ? 'true' : undefined;
}

export function textAttributes(props) {
  return {
    'data-color': colorOf(props['color']),
    'data-bold': flag(props['bold']),
    'data-dim': flag(props['dimColor']),
    'data-italic': flag(props['italic']),
    'data-underline': flag(props['underline']),
  };
}

export function boxStyle(props) {
  const style = [];
  const unit = (value) => typeof value === 'number' ? `${value * 4}px` : undefined;
  const paddingX = unit(props['paddingX'] ?? props['padding']);
  const paddingY = unit(props['paddingY'] ?? props['padding']);
  if (paddingX !== undefined) style.push(`padding-left: ${paddingX}`, `padding-right: ${paddingX}`);
  if (paddingY !== undefined) style.push(`padding-top: ${paddingY}`, `padding-bottom: ${paddingY}`);
  const gap = unit(props['gap']);
  if (gap !== undefined) style.push(`gap: ${gap}`);
  const bordered = props['border'] !== undefined && props['border'] !== false;
  return {
    attributes: {
      'data-direction': props['flexDirection'] === 'row' ? 'row' : 'column',
      'data-border': bordered ? 'true' : undefined,
      'data-color': bordered ? colorOf(props['borderColor']) : undefined,
    },
    style: style.length === 0 ? undefined : style.join('; '),
  };
}
