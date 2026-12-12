const patterns = ['(', '[', '*', 'a**', '{2}', 'a{2,1}', 'a{', 'x{,3}', ']', '}', '\\', '(?<n>a)\\k<n>', '\\k<n>', '(?<n>a)(?<n>b)', '(?<1>a)', '(?x)', 'a)', '(?<=a)b', '(?<!a)b', '(?=a)*a', '(?<=a)*b', '^*', '\\b+', '[b-a]', '[\\d-z]', '[a-\\d]', '\\c', '\\c1', '[\\c1]', '\\8', '\\1(a)', '(a)\\2', '\\x4', '\\u12', '\\07', '[\\b]', '(a)|b\\1', '^(?!Bash$).*', '^(?=.*Edit)(?!.*Multi).*$', '(\\w+)_\\1', 'a{2}b', 'a{2,}?', '(a*)*b', '(?:a|ab)(?:c|bcd)(?:d*)', '.', '[^]', '[]', '\\s', '\\Bx', 'mcp__.*__write', '(?<x>ab)c\\k<x>', 'x*?y', 'ab|cd', '\\uD83D', '\\0', 'a{1,3}$', '(?:)', '()\\1x'];
const inputs = ['', 'a', 'b', 'ab', 'Bash', 'BashOutput', 'Edit', 'MultiEdit', 'foo_foo', 'aab', 'abcd', 'abcbcd', '\n', ' ', 'mcp__fs__write', 'abcab', 'xxy', 'cd', ' ', 'axx', 'aaa', '\u0000', '\u0007', '\b', 'x', 'a\\', '\u0004', '8', '{2}', 'a{', '}', ']', 'k<n>', 'aa', 'ab1', 'Bx', '😀', '-', '5', 'c', 'z', 'cx'];
const out = [];
for (const p of patterns) {
  let re; try { re = new RegExp(p) } catch { out.push([p, null]); continue }
  out.push([p, inputs.map(i => re.test(i) ? 1 : 0).join('')]);
}
console.log(JSON.stringify({ inputs, out }));
