const pm = require(process.argv[2])
const paths = ['a.js','b.js','c.js','ab.js','(a|b).js','xa','xb','x(a|b)','a','b','a|b','(a','a)b','lib/a.js','.js','(a)','x','(a|b']
for (const p of ['(a|b).js','x(a|b)','(a)','a|b','(a|b','a)b','lib/(a|b).js','(a|*).js','(*).js','(a|b)*','((a|b)).js','(a|)x','(|a).js']) {
  let re; try { re = pm.makeRe(p,{dot:true}).source } catch (e) { re = 'ERR '+e.message }
  let m; try { const f = pm(p,{dot:true}); m = paths.filter(x=>f(x)).join(' ') } catch(e) { m = 'ERR' }
  console.log(JSON.stringify([p, re, m]))
}
