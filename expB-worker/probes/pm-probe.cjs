const pm = require(process.argv[2])
for (const p of ['lib/@(a|b).js','lib/*(a|b).js','lib/+(a|b).js','lib/?(a|b).js','lib/!(a|b).js','lib/!(*.d).ts','lib/@(*.js|*.ts)','a/!(b)/c','!(x)','lib/x!(a)y.js','lib/@(a|b)/**'])
  console.log(p, '  ', pm.makeRe(p, { dot: true }).source)
