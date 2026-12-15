import {RegExpParser} from '@eslint-community/regexpp';

const parser = new RegExpParser();
const cache = new Map();
const outside = Symbol('unsupported regular expression');
const requireShape = ok => { if (!ok) throw outside; };
const digits = [[48,57]];
const words = [...digits,[65,90],[95,95],[97,122]];
const spaces = [[9,13],[32,32],[160,160],[0x1680,0x1680],[0x2000,0x200a],
  [0x2028,0x2029],[0x202f,0x202f],[0x205f,0x205f],[0x3000,0x3000],[0xfeff,0xfeff]];
const newlines = [[10,10],[13,13],[0x2028,0x2029]];
const byte = n => '\\x'+n.toString(16).padStart(2,'0');

function sortedRanges(ranges) {
  const result = [];
  for (const [lo,hi] of [...ranges].sort((a,b)=>a[0]-b[0])) {
    const last = result.at(-1);
    if (last && lo <= last[1]+1) last[1] = Math.max(last[1],hi);
    else result.push([lo,hi]);
  }
  return result;
}

function complement(ranges, max) {
  const result = [];
  let next = 0;
  for (const [lo,hi] of sortedRanges(ranges)) {
    if (next < lo) result.push([next,lo-1]);
    next = hi+1;
  }
  if (next <= max) result.push([next,max]);
  return result;
}

// Every atom is constant on every interval of the partition. One byte therefore
// represents exactly one ES input symbol, including a lone surrogate in Unicode mode.
function lower(literal) {
  const {pattern,flags} = parser.parseLiteral(literal);
  requireShape(!flags.unicodeSets && !flags.sticky && !flags.multiline &&
    !(flags.ignoreCase && flags.unicode));
  const max = flags.unicode ? 0x10ffff : 0xffff;
  const boundaries = new Set([0]);
  const atoms = new Map();
  function range(lo,hi) {
    const ranges = [[lo,hi]];
    if (flags.ignoreCase) {
      // Legacy (non-u) canonicalization never folds a non-ASCII symbol to ASCII.
      requireShape(hi <= 127);
      for (const [base,offset] of [[65,32],[97,-32]]) {
        const first = Math.max(base,lo), last = Math.min(base+25,hi);
        if (first <= last) ranges.push([first+offset,last+offset]);
      }
    }
    return sortedRanges(ranges);
  }
  function charset(node) {
    switch (node.type) {
      case 'Character': return range(node.value,node.value);
      case 'CharacterClassRange': return range(node.min.value,node.max.value);
      case 'CharacterClass': {
        const ranges = sortedRanges(node.elements.flatMap(charset));
        return node.negate ? complement(ranges,max) : ranges;
      }
      case 'CharacterSet': {
        if (node.kind === 'any') return flags.dotAll ? [[0,max]] : complement(newlines,max);
        const ranges = {word:words,digit:digits,space:spaces}[node.kind];
        requireShape(ranges);
        return node.negate ? complement(ranges,max) : ranges;
      }
      default: throw outside;
    }
  }
  function group(node) {
    const alternatives = node.alternatives.map(alt => {
      const items = alt.elements.map(visit);
      return {tokens:items.flatMap(part=>part.tokens), nullable:items.every(part=>part.nullable),
        capture:items.some(part=>part.capture), cost:items.reduce((a,b)=>a+b.cost,1),
        sample:items.map(part=>part.sample).join('')};
    });
    const tokens = [];
    for (const [i,alt] of alternatives.entries()) {
      if (i) tokens.push('|');
      tokens.push(...alt.tokens);
    }
    return {tokens,nullable:alternatives.some(a=>a.nullable),capture:alternatives.some(a=>a.capture),
      cost:alternatives.reduce((a,b)=>a+b.cost,1),sample:alternatives[0].sample};
  }
  function visit(node) {
    if (node.type === 'Group' || node.type === 'CapturingGroup') {
      requireShape(!node.name && !node.modifiers);
      const part = group(node), capture = node.type === 'CapturingGroup';
      return {...part,capture:capture || part.capture,tokens:[capture?'(':'(?:',...part.tokens,')']};
    }
    if (node.type === 'Assertion') {
      requireShape(node.kind === 'start' || node.kind === 'end');
      return {tokens:[node.kind === 'start'?'\\A':'\\z'],nullable:true,capture:false,cost:1,sample:''};
    }
    if (node.type === 'Quantifier') {
      const part = visit(node.element);
      // Repetition of nullable groups or nested captures can select different
      // submatches in Rust and ECMAScript. Keep these on the pending list.
      requireShape(!part.nullable && (!part.capture || node.max <= 1));
      const cost = (Number.isFinite(node.max)?node.max:node.min+1)*part.cost;
      requireShape(cost < 2048);
      const count = node.max === Infinity ? (node.min===0?'*':node.min===1?'+':'{'+node.min+',}') :
        node.min===node.max ? '{'+node.min+'}' : '{'+node.min+','+node.max+'}';
      return {...part,tokens:[...part.tokens,count+(node.greedy?'':'?')],cost,nullable:node.min===0,
        sample:part.sample.repeat(node.min)};
    }
    const ranges = charset(node);
    for (const [lo,hi] of ranges) {
      boundaries.add(lo);
      if (hi < max) boundaries.add(hi+1);
    }
    atoms.set(node,ranges);
    const representative = ranges.find(([lo,hi])=>lo<=97 && hi>=97) ? 97 : ranges[0]?.[0];
    return {tokens:[node],nullable:false,capture:false,cost:1,
      sample:representative===undefined?'':String.fromCodePoint(representative)};
  }
  const body = group(pattern);
  const starts = [...boundaries].sort((a,b)=>a-b);
  requireShape(starts.length <= 256 && body.cost < 2048);
  const indexes = new Map(starts.map((start,index)=>[start,index]));
  const classes = new Map();
  const samples = new Set([body.sample,body.sample+body.sample]);
  for (const [node,ranges] of atoms) {
    const pieces = [];
    for (const [lo,hi] of ranges) {
      const a=indexes.get(lo), b=hi===max ? starts.length-1 : indexes.get(hi+1)-1;
      pieces.push(byte(a)+(a===b?'':'-'+byte(b)));
      if (samples.size < 32) samples.add(String.fromCodePoint(lo));
    }
    classes.set(node,pieces.length?'['+pieces.join('')+']':'[^\\x00-\\xff]');
  }
  return {literal, unicode:flags.unicode,global:flags.global,starts,
    source:body.tokens.map(t=>typeof t==='string'?t:classes.get(t)).join(''), samples:[...samples]};
}

export function scalarRegex(literal) {
  if (cache.has(literal)) return cache.get(literal);
  let result;
  try { result=lower(literal); }
  catch (error) { if (error!==outside && !(error instanceof SyntaxError)) throw error; }
  cache.set(literal,result);
  return result;
}

export function rustPattern(shape) {
  if (!shape) throw Error('Unsupported ECMAScript pattern for Rust');
  return 'crate::scalar_pattern::Pattern::new(r"'+shape.source+'", &['+shape.starts.join(', ')+'], '+shape.unicode+')';
}
