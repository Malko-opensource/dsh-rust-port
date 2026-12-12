import path from 'node:path'
const inputs = ['C:\\a\\..\\b', 'c:/x/', 'C:\\', 'C:/', 'C:\\work\\.\\proj\\\\sub\\', '\\\\server\\share\\a\\..\\b', '\\\\server\\share', '\\\\server\\share\\', '//server/share/dir/', '\\\\?\\C:\\long\\path', 'C:\\a\\..\\..\\..', '\\\\server\\share\\..\\x']
console.log(JSON.stringify(inputs.map(p => [p, path.win32.isAbsolute(p), path.win32.resolve(p)])))
const posix = ['/a/../b', '//x//y/', '/', '/a/./b/..']
console.log(JSON.stringify(posix.map(p => [p, path.posix.resolve(p)])))
