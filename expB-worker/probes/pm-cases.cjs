const pm = require(process.argv[2])
const cases = {
  'lib/@(a|b).js': ['lib/a.js','lib/b.js','lib/ab.js','lib/.js'],
  'lib/?(a|b).js': ['lib/.js','lib/a.js','lib/aa.js'],
  'lib/+(a|b).js': ['lib/.js','lib/abba.js','lib/c.js'],
  'lib/*(a|b).js': ['lib/.js','lib/abba.js','lib/abc.js'],
  'lib/+(a|aa).js': ['lib/a.js','lib/aa.js','lib/+(a|aa).js','lib/aaa.js'],
  'lib/*(a|*).js': ['lib/a.js','lib/*(a|*).js'],
  'lib/!(a|b).js': ['lib/a.js','lib/c.js','lib/ab.js','lib/ca.js','lib/.js','lib/x/y.js'],
  'lib/!(*.d).ts': ['lib/a.ts','lib/a.d.ts','lib/d.ts'],
  'lib/!(x)': ['lib/x','lib/xy','lib/y'],
  'a/!(b)/c': ['a/b/c','a/bc/c','a/cb/c'],
  'lib/x!(a)y.js': ['lib/xy.js','lib/xay.js','lib/xby.js'],
  'lib/@(*.js|*.ts)': ['lib/a.js','lib/a.ts','lib/a.md'],
  'lib/@(a|b)/**': ['lib/a','lib/a/x/y','lib/c/x'],
  'lib/{a,@(b|c)}.js': ['lib/a.js','lib/c.js','lib/d.js'],
}
const out = []
for (const [p, paths] of Object.entries(cases)) { const m = pm(p, { dot: true }); for (const path of paths) out.push([p, path, m(path)]) }
console.log(JSON.stringify(out))
