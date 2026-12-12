const pm = require(process.argv[2])
for (const p of ['lib/{1..3}.js','lib/{a..c}.js','lib/{1..10..2}.js','lib/{01..3}.js','lib/{3..1}.js','lib/{-1..1}.js']) {
  const m = pm(p, { dot: true })
  console.log(p, pm.makeRe(p,{dot:true}).source, ['lib/1.js','lib/2.js','lib/3.js','lib/4.js','lib/10.js','lib/b.js','lib/{1..3}.js','lib/01.js','lib/-1.js','lib/0.js','lib/5.js'].filter(x=>m(x)).join(' '))
}
