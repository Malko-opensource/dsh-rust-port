const pm = require(process.argv[2])
const paths = ['a','b','ab','aab','ba','a.js','b.js','ab.js','(a|b)+','a+','a(.js','b.js','a\\(.js','x.js','abx','(a|b)?.js','ax.js','a.js.js']
for (const p of ['(a|b)+','(a|b)+.js','(a|b)*.js','(a|b)?.js','(a|b){1,2}','@((a|b)).js','(a\\(|b).js','@(a\\(|b).js','(a\\)|b).js']) {
  let re; try { re = pm.makeRe(p,{dot:true}).source } catch (e) { re = 'ERR '+e.message }
  let m; try { const f = pm(p,{dot:true}); m = paths.filter(x=>f(x)).join(' ') } catch(e) { m = 'ERR' }
  console.log(JSON.stringify([p, re, m]))
}
