// Records V8 JSON.parse SyntaxError text for timeline/json.rs (json_parse_error).
// Run: node record-json-errors.mjs > <port>/runtime/src/experimental/timeline/test_frames/json_parse_errors.json
const base = [...['', ' ', 'x', '{', '{"a"', '{"a":', '{"a":1', '{"a":1,', '[1', '[1,', '[1 2]', '{"a" 1}', '{a:1}', '"abc', '"a\u0001"', '"\\x"', '1e', '-', '1.', '01', '{} x', 'undefined', 'tru', 'nul', '"\\u12g4"', '{"a":1}}', 'x'.repeat(50), '{"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa": ?}', '\n\n  {"a":\n x}', '[,]', '{,}', '😀', '{"a":😀}', 'abc'.repeat(30)+'\n?'],
  ...['trx','nulx','tx','tr1','tr"','1x','[1]x','-x','-','--1','1.x','1ex','1e+','1E-x','"\\u12','"\\','"\\u','tru e','[ ]','{"a":1 "b"}','tRUE','NaN','Infinity','[object Object]','-01','-0','0x','00','{"a":1,}','[1,]','\r\n\r\n x','\r\r\n?','a\rb','{"a":"b\n"}','  ','{"a":{"b":[1,2,{"c":tru}]}}','{"key": "value", "other": [1, 2, 3], "z": nope}','["0123456789012345678901234567890"x]','"\\uD83D"x','{"x":1}\n```','é','{"é":é}','[1,2,3,4,5,6,7,8,9,10,11,x]', '0123456789 x', '{"a":1}  \t\n', '\t[\n1\n,\n]']]
let seed = 7
const rand = n => { seed = (seed * 1103515245 + 12345) % 2147483648; return seed % n }
const alphabet = ['{','}','[',']',':',',','"','\\','u','0','1','9','-','+','.','e','E','t','r','u','e','f','a','l','s','n',' ','\n','\r','\t','x','é','😀','\u0001','A','/']
const valid = ['{"a":[1,2.5e3,-0,"x\\u00e9"],"b":{"c":null,"d":true}}', '[{"k":"v"},[[]],{}]']
for (let i = 0; i < 400; i++) {
  let s
  if (i % 2 === 0) { const v = valid[rand(2)]; const p = rand(v.length); s = v.slice(0, p) + alphabet[rand(alphabet.length)] + v.slice(p + rand(2)) }
  else { s = ''; const n = 1 + rand(30); for (let j = 0; j < n; j++) s += alphabet[rand(alphabet.length)] }
  base.push(s)
}
const out = []
for (const c of base) { try { JSON.parse(c); out.push([c, null]) } catch (e) { out.push([c, String(e)]) } }
process.stdout.write(JSON.stringify(out))
