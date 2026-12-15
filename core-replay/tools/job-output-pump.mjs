import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const pumpSource='packages/jobs/jobs-local/src/pump.ts';
export const pumpTarget='runtime/src/job_output_pump/derived.rs';

export function jobOutputPump(bytes) {
  const tree=ts.createSourceFile(pumpSource,bytes.toString(),ts.ScriptTarget.Latest,true);
  const factory=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='startPump');
  if(tree.parseDiagnostics.length||factory?.body?.statements.length!==5)
    throw Error('Unmapped job output pump body');
  const body=ts.createPrinter({removeComments:true}).printNode(ts.EmitHint.Unspecified,factory.body,tree).replace(/\s+/gu,' ');
  const sequence=[
    '!Number.isFinite(pollMs) || pollMs <= 0',
    'sources.map(source => ({ source, cursor: 0 }))',
    'for (const [index, state] of states.entries())',
    'const read = source.read(state.cursor)',
    'state.cursor = read.nextOffset',
    'sink.spill(index, read.spillPath)',
    'if (read.text.length === 0) continue',
    'if (source.channel === undefined && !read.lossy)',
    'sink.append(read.text)',
    'source.channel !== undefined ? { channel: source.channel }',
    'read.lossy ? { gapBefore: true as const }',
    'settled = true',
    'clearTimeout(timer)',
    'wake?.()',
    'until.then(finish, finish)',
    'while (!settled)',
    'drain()',
    'timer = setTimeout(resolve, pollMs)',
    'wake = undefined',
    'timer = undefined',
    'drain()',
    'return { done }',
  ];
  let cursor=0;
  for(const stage of sequence){
    const found=body.indexOf(stage,cursor);
    if(found<0)throw Error('Unmapped job output pump stage: '+stage);
    cursor=found+stage.length;
  }
  const error=body.match(/throw new Error\(`([^`]+)\$\{JSON\.stringify\(pollMs\)\}`\)/u)?.[1];
  if(!error)throw Error('Unmapped pump timer error');
  return `// Generated from the pinned job output pump.
pub fn start_pump<S, F>(
    mut sources: Vec<OutputSource>,
    mut sink: S,
    poll_ms: f64,
    until: F,
) -> Result<tokio::task::JoinHandle<Result<S, String>>, String>
where
    S: PumpSink + Send + 'static,
    F: Future + Send + 'static,
{
    if !poll_ms.is_finite() || poll_ms <= 0.0 {
        return Err(${rustString(error)}.to_owned() + &timer_error_value(poll_ms));
    }

    let poll = node_timer(poll_ms);
    let first = drain(&mut sources, &mut sink);
    let mut deadline = Instant::now() + poll;
    Ok(tokio::spawn(async move {
        first?;
        tokio::pin!(until);
        loop {
            tokio::select! {
                biased;
                _ = &mut until => break,
                _ = tokio::time::sleep_until(deadline) => {
                    drain(&mut sources, &mut sink)?;
                    deadline = Instant::now() + poll;
                }
            }
        }
        drain(&mut sources, &mut sink)?;
        Ok(sink)
    }))
}

fn drain(sources: &mut [OutputSource], sink: &mut impl PumpSink) -> Result<(), String> {
    for (index, source) in sources.iter_mut().enumerate() {
        let read = (source.read)(source.cursor)?;
        source.cursor = read.next_offset;
        sink.spill(index, read.spill_path);
        if read.text.0.is_empty() {
            continue;
        }
        sink.append(read.text, AppendOptions {
            channel: source.channel,
            gap_before: read.lossy.then_some(LiteralBool::<true>),
        });
    }
    Ok(())
}
`;
}
