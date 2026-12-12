<<<<
pub fn assemble_summary(chunks: &[Value]) -> Result<(Vec<Value>, Vec<Value>, Option<Value>), CompactionError> {
    let mut assembler = super::assembler::BlockAssembler::default();
    for chunk in chunks {
        assembler.push(chunk).map_err(CompactionError::plain)?;
    }
    let usage = assembler.usage();
====
pub fn assemble_summary(chunks: &[Value]) -> Result<(Vec<Value>, Vec<Value>, Option<Value>), CompactionError> {
    let mut assembler = super::assembler::BlockAssembler::default();
    for chunk in chunks {
        assembler.push(chunk).map_err(CompactionError::plain)?;
    }
    summary_of(&assembler)
}

/// The summary of a fully pushed stream (`finishError` + `summaryText`).
fn summary_of(
    assembler: &super::assembler::BlockAssembler,
) -> Result<(Vec<Value>, Vec<Value>, Option<Value>), CompactionError> {
    let usage = assembler.usage();
>>>>
<<<<
        let mut chunks = Vec::new();
        while let Some(chunk) = stream.next().await {
            chunks.push(chunk);
        }
        let (summary, raw_output, usage) = assemble_summary(&chunks)?;
====
        // Pushed as they arrive: an invalid chunk fails the summarizer at
        // once, without waiting for the stream to end (summarizer.ts:161).
        let mut assembler = super::assembler::BlockAssembler::default();
        while let Some(chunk) = stream.next().await {
            assembler.push(&chunk).map_err(CompactionError::plain)?;
        }
        let (summary, raw_output, usage) = summary_of(&assembler)?;
>>>>
