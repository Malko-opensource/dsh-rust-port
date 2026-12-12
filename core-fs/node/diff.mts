import { computeHunkDiffs } from '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/fs/tool-fs/src/diff.ts'
const cases: [string, string][] = [
  ['a\nb\nc\n', 'a\nB\nc\n'],
  ['', 'x\n'],
  ['x', ''],
  ['1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n', '1\nX\n3\n4\n5\n6\n7\n8\n9\n10\nY\n12\n'],
  ['a\r\nb\r\n', 'a\r\nc\r\n'],
  ['no newline', 'no newline\n'],
  ['same\n', 'same\n'],
  ['p\nq\nr\ns\nt\nu\nv\nw\n', 'q\nr\nINS\ns\nt\nu\nv\nw\nz\n'],
]
console.log(JSON.stringify(cases.map(([a, b]) => computeHunkDiffs('/f', a, b))))
