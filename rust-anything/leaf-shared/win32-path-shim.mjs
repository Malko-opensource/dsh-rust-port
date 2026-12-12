// `node:path` as `path.win32`, for win32-path.mjs.
const win32 = process.getBuiltinModule('node:path').win32
export default win32
export const { basename, delimiter, dirname, extname, format, isAbsolute, join, matchesGlob, normalize, parse, posix,
  relative, resolve, sep, toNamespacedPath } = win32
export { win32 }
