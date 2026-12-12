const pm = require(process.argv[2])
const paths = ['a','b','ab','aab','x','ax','bx','abx','@','(','@x','a+','a?x','a.js','ab.js','.js','[','b@']
for (const p of ['@(a|b)+','@(a|b)?x','@(a|b)*','?(a|b)+','+(a|b)?x','*(a|b)+','@([@(])','@([@(])x','([@(])','@(a|[(])','(a|b)+?','@(a|b)+.js']) {
  let re; try { re = pm.makeRe(p,{dot:true}).source } catch (e) { re = 'ERR '+e.message }
  let m; try { const f = pm(p,{dot:true}); m = paths.filter(x=>f(x)).join(' ') } catch(e) { m = 'ERR' }
  console.log(JSON.stringify([p, re, m]))
}
