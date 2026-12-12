for (const d of [3000,10000,30000,100000]) { try{ new RegExp('('.repeat(d)+')'.repeat(d)); console.log('depth',d,'ok') }catch(e){console.log('depth',d,e.constructor.name, e.message.slice(-60))} }
for (const d of [10000,100000]) { try{ new RegExp('(?:'.repeat(d)+')'.repeat(d)); console.log('nc depth',d,'ok') }catch(e){console.log('nc depth',d,e.constructor.name, e.message.slice(-60))} }
console.log(/(?:a|b)*c/.test('ab'.repeat(500000)+'c'));
console.log(/^(a+)+$/.test('a'.repeat(1000000)));
