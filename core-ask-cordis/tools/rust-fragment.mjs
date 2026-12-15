// Independently recognize target programs for which equality classes are exhaustive.
// rustc subsequently checks actual Rust syntax, binding, lifetimes and operand types.
export function inspectRust(source) {
  const lines = source.split(/\r?\n/).filter(line => !line.trimStart().startsWith('//'));
  const lint = '#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]';
  const text = lines.join('\n').trimStart().replace(lint, '').trim();
  const lex = /\s+|->|==|!=|&&|\|\||'[A-Za-z]+|[A-Za-z_][A-Za-z0-9_]*|[0-9]+|[(){}\[\],;:=&!<>]/gy;
  const tokens = [];
  for (let i = 0; i < text.length;) {
    lex.lastIndex = i;
    const m = lex.exec(text);
    if (!m) throw new Error('unrecognized Rust token at offset ' + i);
    if (m[0].trim()) tokens.push(m[0]);
    i = lex.lastIndex;
  }
  const literals = new Set();
  const exports = new Map();
  let at = 0;
  const peek = () => tokens[at];
  function take(token) {
    if (peek() !== token) throw new Error(`expected Rust ${token}, found ${peek() ?? 'EOF'}`);
    at++;
  }
  function name() {
    const token = tokens[at++];
    // Restrict references to the converter's value namespace; never accept a Rust path or call.
    if (!token || !/^(?:[Cpf]_\w+|TEXT_\d+)$/.test(token)) throw new Error('unexpected Rust name: ' + token);
    return token;
  }
  function type() {
    if (peek() === 'bool') { take('bool'); return 'boolean'; }
    take('&');
    if (peek() === "'a" || peek() === "'static") at++;
    take('['); take('u16'); take(']');
    return 'string';
  }
  function expression() {
    if (peek() === 'true' || peek() === 'false') { at++; return; }
    if (peek() !== '(') { name(); return; }
    take('(');
    if (peek() === 'if') {
      take('if'); expression(); take('{'); expression(); take('}');
      take('else'); take('{'); expression(); take('}');
    } else if (peek() === '!') {
      take('!'); expression();
    } else {
      expression();
      if (!['==', '!=', '&&', '||'].includes(peek())) throw new Error('unexpected Rust operator: ' + peek());
      at++; expression();
    }
    take(')');
  }
  while (at < tokens.length) {
    const exported = peek() === 'pub';
    if (exported) take('pub');
    const kind = peek();
    if (kind !== 'const' && kind !== 'fn') throw new Error('unexpected Rust item: ' + kind);
    at++;
    const id = name();
    const params = [];
    let result;
    if (kind === 'const') {
      take(':'); result = type(); take('=');
      if (result === 'boolean') {
        if (!['true', 'false'].includes(peek())) throw new Error('expected boolean literal');
        at++;
      } else {
        take('&'); take('[');
        let value = '';
        while (peek() !== ']') {
          const n = tokens[at++];
          if (!n || !/^\d+$/.test(n) || Number(n) > 65535) throw new Error('invalid u16 constant');
          value += String.fromCharCode(Number(n));
          if (peek() !== ']') take(',');
        }
        take(']'); literals.add(value);
      }
      take(';');
    } else {
      if (peek() === '<') { take('<'); take("'a"); take('>'); }
      take('(');
      while (peek() !== ')') {
        name(); take(':'); params.push(type());
        if (peek() !== ')') take(',');
      }
      take(')'); take('->'); result = type();
      take('{'); expression(); take('}');
    }
    if (exported) exports.set(id, { kind, params, type: result });
  }
  return { literals, exports };
}
