// Two regular languages used by the settings corpus: anchored ASCII expressions
// under /u, and a literal prefix, one unbounded negated character class and a
// literal suffix. In the second language, UTF-16 surrogate pairs cannot be
// split by adjacent classes or bounded quantifiers. Spell out ECMAScript \s:
// the Unicode White_Space property in the Rust engine has a different set.
const jsSpace='\\x{0009}-\\x{000d}\\x{0020}\\x{00a0}\\x{1680}\\x{2000}-\\x{200a}\\x{2028}\\x{2029}\\x{202f}\\x{205f}\\x{3000}\\x{feff}';
export function settingPattern(literal){
  if(literal.length>512)return;
  const end=literal.lastIndexOf('/'),source=literal.slice(1,end),flags=literal.slice(end+1);
  if(literal[0]!=='/'||end<2)return;
  try{new RegExp(source,flags);}catch{return;}
  // Keep compiled regex size bounded under nested finite repetitions.
  if(flags==='u'&&!source.includes('--')&&!/\)\{/.test(source)&&/^\^(?:[A-Za-z0-9:_-]|\[[A-Za-z0-9-]+\]|\(\?:|\)|[?*+]|\{[0-9]{1,2}(?:,[0-9]{1,2})?\})+\$$/.test(source))
    return {literal,rust:source};
  if(flags===''&&/^\^(?:[A-Za-z0-9:_-]|\\\/)*\[\^(?:[A-Za-z0-9/]|\\s)+\]\+(?:[A-Za-z0-9:_-]|\\\/)+\$?$/.test(source))
    return {literal,rust:source.replaceAll('\\/','/').replaceAll('\\s',jsSpace)};
}
