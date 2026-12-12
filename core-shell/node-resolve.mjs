import path from 'node:path'
const cases = [
  ['C:\\Users\\me', 'sub\\dir'], ['C:\\Users\\me', '..\\..\\x'], ['\\\\server\\share\\proj', 'logs'],
  ['\\\\server\\share', '..\\up'], ['C:\\work', 'D:logs'], ['C:\\work', 'C:logs'], ['C:\\work', '\\rooted'],
  ['C:\\work', 'a/./b//c/'], ['\\\\server\\share\\a', '\\\\other\\s2\\b'], ['C:\\', '..'],
]
for (const [a, b] of cases) console.log(JSON.stringify([a, b, path.win32.resolve(a, b)]))
for (const [a, b] of [['/s/one', 'a/../b/./c'], ['/w', '/abs/x/..'], ['/', '../..'], ['/a/b', '../../../c/']]) console.log(JSON.stringify([a, b, path.posix.resolve(a, b)]))
