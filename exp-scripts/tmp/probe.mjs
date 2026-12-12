const pats = ['(?i:edit)','(?<\\u0061>x)\\k<a>','(?<n>a)|(?<n>b)','(?<a²>x)','(?-i:a)','(?i-i:a)','(?ii:a)','(?-:a)','(?i)','(?ms-i:a)','(?<\\u{61}>x)','(?<a\\u200c>x)','(?<$>x)','(?<_a1>x)','(?<1a>x)','((?<n>a)|(?<n>b))(?<n>c)','(?:(?<n>a)|b)|(?<n>c)','(?<n>a)(?<n>b)','(?<\\ud835\\udc9c>x)','(?<𝒜>x)','(?<n>a)|\\k<n>','\\k<n>|(?<n>a)'];
const out={};
for (const p of pats){ try{ new RegExp(p); out[p]='ok'} catch(e){ out[p]='throw: '+e.message } }
console.log(JSON.stringify(out,null,1));
console.log(/^aa(?<=(a+))\1$/.test('aaaa'), /(?i:edit)/.test('EDIT'));
let d=3000; try{ new RegExp('('.repeat(d)+')'.repeat(d)); console.log('depth',d,'ok') }catch(e){console.log('depth',d,e.message)}
d=100000; try{ new RegExp('('.repeat(d)+')'.repeat(d)); console.log('depth',d,'ok') }catch(e){console.log('depth',d,e.message)}
try{ console.log(new RegExp('(?:a|b)*c').test('ab'.repeat(500000)+'c')) }catch(e){console.log('long',e.message)}
