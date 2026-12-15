// Generated from the pinned job output pump.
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
        return Err("invalid pump pollMs: expected a positive finite number of milliseconds, got ".to_owned() + &timer_error_value(poll_ms));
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
