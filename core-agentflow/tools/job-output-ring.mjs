import ts from 'typescript';

export const ringSource='packages/jobs/jobs-local/src/ring.ts';
export const ringTarget='runtime/src/job_output_ring/derived.rs';

export function jobOutputRing(bytes) {
  const tree=ts.createSourceFile(ringSource,bytes.toString(),ts.ScriptTarget.Latest,true);
  const tail=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='utf8Tail');
  const ring=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==='OutputRing');
  const methods=new Map(ring?.members.filter(ts.isMethodDeclaration).map(node=>[node.name.getText(),node.body]));
  const printer=ts.createPrinter({removeComments:true});
  function checked(node,count,fragments){
    if(!node||node.statements.length!==count)throw Error('Unmapped job output ring statements');
    const body=printer.printNode(ts.EmitHint.Unspecified,node,tree).replace(/\s+/gu,' ');
    let cursor=0;
    for(const fragment of fragments){
      const at=body.indexOf(fragment,cursor);
      if(at<0)throw Error('Unmapped job output ring operation: '+fragment);
      cursor=at+fragment.length;
    }
    return body;
  }
  if(tree.parseDiagnostics.length||ring?.members.length!==7)throw Error('Unmapped job output ring class');
  const encoding=checked(tail?.body,5,[
    "Buffer.from(text, 'utf8')",'let start = raw.length - maxBytes',
    'while (start < raw.length','start += 1','raw.subarray(start)',"text: tail.toString('utf8'), bytes: tail.length"]);
  const [ , mask, marker]=encoding.match(/\(\(raw\[start\] as number\) & (0x[0-9a-f]+)\) === (0x[0-9a-f]+)/iu) ?? [];
  if(!mask||!marker||Number(mask)!==0xc0||Number(marker)!==0x80)throw Error('Unmapped UTF-8 continuation test');
  checked(methods.get('append'),7,[
    'if (text.length === 0) return false',"Buffer.byteLength(text, 'utf8')",'at: this.total, text, bytes',
    'options?.channel !== undefined ? { channel: options.channel }',
    'options?.gapBefore !== undefined ? { gapBefore: options.gapBefore }',
    'this.total += bytes','this.retainedBytes += bytes','this.trim(cap)','return true']);
  checked(methods.get('trim'),4,[
    'while (this.retainedBytes > cap && this.chunks.length > 1)','this.chunks.shift()',
    'this.retainedBytes -= dropped.bytes','this.chunks.length === 1 ? this.chunks[0] : undefined',
    'single !== undefined && single.bytes > cap','utf8Tail(single.text, cap)',
    'single.at += single.bytes - tail.bytes','single.text = tail.text','single.bytes = tail.bytes',
    'single.gapBefore = true','this.retainedBytes = tail.bytes','this.earliest = this.chunks[0]?.at ?? this.total']);
  const read=checked(methods.get('readFrom'),3,[
    'const chunks = []','for (const chunk of this.chunks)',
    'if (chunk.at + chunk.bytes','continue','at: chunk.at, text: chunk.text',
    'chunk.channel !== undefined ? { channel: chunk.channel }',
    'chunk.gapBefore !== undefined ? { gapBefore: chunk.gapBefore }',
    'return { chunks, next: this.total, lossy: from < this.earliest }']);
  const comparator=read.match(/chunk\.at \+ chunk\.bytes (<=|<) from/u)?.[1];
  if(!comparator)throw Error('Unmapped job output offset comparison');
  return `// Generated from the pinned job output ring.
impl OutputRing {
    pub fn append(&mut self, text: WireText, options: AppendOptions, cap: u64) -> bool {
        if text.0.is_empty() {
            return false;
        }
        let bytes = String::from_utf16_lossy(&text.0).len() as u64;
        self.chunks.push_back(RingChunk {
            bytes,
            wire: Chunk { at: self.total, text, options },
        });
        self.total += bytes;
        self.retained_bytes += bytes;
        self.trim(cap);
        true
    }

    pub fn trim(&mut self, cap: u64) {
        while self.retained_bytes > cap && self.chunks.len() > 1 {
            let dropped = self.chunks.pop_front().expect("there is a retained head");
            self.retained_bytes -= dropped.bytes;
        }
        if let Some(single) = self.chunks.front_mut().filter(|chunk| chunk.bytes > cap) {
            let raw = String::from_utf16_lossy(&single.wire.text.0);
            let bytes = raw.as_bytes();
            let mut start = bytes.len() - cap as usize;
            while start < bytes.len() && (bytes[start] & ${mask.toLowerCase()}) == ${marker.toLowerCase()} {
                start += 1;
            }
            let tail = &raw[start..];
            single.wire.at += single.bytes - tail.len() as u64;
            single.wire.text = WireText(tail.encode_utf16().collect());
            single.bytes = tail.len() as u64;
            single.wire.options.gap_before = Some(LiteralBool::<true>);
            self.retained_bytes = single.bytes;
        }
        self.earliest = self.chunks.front().map_or(self.total, |head| head.wire.at);
    }

    pub fn read_from(&self, from: u64) -> OutputRead {
        let chunks = self.chunks.iter().filter_map(|chunk| {
            if chunk.wire.at + chunk.bytes ${comparator} from {
                return None;
            }
            Some(chunk.wire.clone())
        }).collect();
        OutputRead { chunks, next: self.total, lossy: from < self.earliest }
    }
}
`;
}
