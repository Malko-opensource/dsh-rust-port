use super::{
    is,
    legacy_dispositions::V0_V1,
    object, read, required, set,
    v0_normalization::Normalizer,
    v1_stream::{time, Run, Stream},
    v2_rows::fields,
    v4_admission::{child, count, nonempty},
    Fields, HistoricalChild, RawValue, WireText,
};
use crate::{session_files::Header, session_history::physical_sources};
use std::ops::Range;

struct Event {
    kind: String,
    seq: usize,
    time: i64,
    row: Fields,
}

impl Event {
    fn decode(kind: String, row: Fields) -> Result<Self, String> {
        let seq = usize::try_from(count(&row, "seq")?).map_err(|error| error.to_string())?;
        let time = time(read(&row, "time")?)?;
        Ok(Self {
            kind,
            seq,
            time,
            row,
        })
    }

    fn data(&self) -> Result<Fields, String> {
        child(&self.row, "data")
    }

    fn admit(&self, data: &Fields) -> Result<(), String> {
        fields(
            &self.row,
            &["type", "seq", "time", "data"],
            &["ignorable", "sourceEventSeqs", "surfaceOp"],
            &self.kind,
        )?;
        if self.row.contains_key("ignorable") && read::<bool>(&self.row, "ignorable") != Ok(true) {
            return Err("V1 ignorable must be true when present".into());
        }
        let (_, required, optional) = V0_V1
            .iter()
            .find(|(kind, _, _)| *kind == self.kind)
            .ok_or_else(|| format!("V1 contains an unclassified event {}", self.kind))?;
        if self.kind == "subagent/descriptor" && !matches!(count(data, "version")?, 1..=3) {
            return Ok(());
        }
        if self.kind == "session-log-deepseek/delivery-accepted" {
            return fields(data, required, &["sessionFormatVersion"], &self.kind);
        }
        fields(data, required, optional, &self.kind)
    }
}

enum Row {
    Event(Event),
    Run(Run),
}

/// The V1 physical decoder keeps packed chunks compact and uses the header's seed length.
pub(crate) struct V1Log {
    rows: Vec<Row>,
    cut: usize,
    count: usize,
}

pub(super) struct V1Decoder {
    log: V1Log,
    issue: Option<String>,
}

impl V1Decoder {
    pub(super) fn new(cut: usize) -> Self {
        Self { log: V1Log { rows: Vec::new(), count: 0, cut }, issue: None }
    }

    pub(super) fn push(&mut self, row: Result<Fields, String>) -> Result<(), String> {
        let decoded = row.and_then(|mut row| {
            let kind: String = read(&row, "type")?;
            if matches!(kind.as_str(), "text-chunks" | "reasoning-chunks" | "tool-call-chunks") {
                return Ok(Row::Run(Run::decode(&row, &kind)?));
            }
            if let Some(raw) = row.get("sourceEventSeqs") {
                let seq = usize::try_from(super::v4_admission::count(&row, "seq")?)
                    .map_err(|error| error.to_string())?;
                let sources = physical_sources(raw, seq)?;
                set(&mut row, "sourceEventSeqs", sources)?;
            }
            Ok(Row::Event(Event::decode(kind, row)?))
        });
        let row = match decoded {
            Ok(row) => row,
            Err(error) => {
                self.issue.get_or_insert(error);
                return Ok(());
            }
        };
        let (first, size, closes_turn) = match &row {
            Row::Event(event) => (event.seq, 1, event.kind == "turn/end"),
            Row::Run(run) => (run.first, run.len(), false),
        };
        if first != self.log.count {
            self.issue.get_or_insert_with(|| "V1 physical rows are not dense".to_owned());
        }
        if let Some(issue) = &self.issue {
            return if closes_turn { Err(issue.clone()) } else { Ok(()) };
        }
        self.log.count = self.log.count.checked_add(size).ok_or("V1 event count overflow")?;
        self.log.rows.push(row);
        Ok(())
    }

    pub(super) fn finish(self) -> Result<V1Log, String> {
        if self.log.cut > self.log.count {
            return Err("V1 seed length exceeds the decoded event count".into());
        }
        Ok(self.log)
    }
}

impl V1Log {
    pub(crate) fn child_descriptor(
        &self,
        header: &Header,
        path: &str,
    ) -> Result<HistoricalChild, String> {
        let mut events = Vec::new();
        let mut normalizer =
            (header.stored_version == 0).then(|| Normalizer::new(header, self.cut));
        for row in &self.rows {
            if let Row::Event(event) = row {
                if let Some(normalizer) = &mut normalizer {
                    let mut row = event.row.clone();
                    let mut kind = event.kind.clone();
                    normalizer.event(&mut kind, event.seq, &mut row)?;
                    if kind == "subagent/descriptor" && event.seq >= self.cut {
                        events
                            .push(serde_json::to_string(&row).map_err(|error| error.to_string())?);
                    }
                    continue;
                }
                let tag = WireText::from(event.kind.as_str());
                if !V0_V1.iter().any(|(kind, _, _)| *kind == event.kind)
                    && !crate::session_history::is_known_event_type(&tag)
                    && read::<bool>(&event.row, "ignorable") != Ok(true)
                {
                    return Err("V1 child contains an unknown required event".into());
                }
                if event.kind == "subagent/descriptor" && event.seq >= self.cut {
                    events.push(
                        serde_json::to_string(&event.row).map_err(|error| error.to_string())?,
                    );
                }
            }
        }
        HistoricalChild::collect(header, 0, &events, Some(path))
    }

    pub(crate) fn into_v2(self, header: &Header) -> Result<(Vec<String>, usize), String> {
        let mut state = Migration {
            header,
            source_cut: self.cut,
            target_cut: (!header.seeded).then_some(0),
            output: Vec::new(),
            mapping: vec![None; self.count],
            pending: None,
            turn: None,
            step: None,
            splice_before: false,
            last_time: header.created_at as i64,
        };
        let mut normalizer =
            (header.stored_version == 0).then(|| Normalizer::new(header, self.cut));
        for row in self.rows {
            match row {
                Row::Event(mut event) => {
                    if let Some(normalizer) = &mut normalizer {
                        normalizer.event(&mut event.kind, event.seq, &mut event.row)?;
                    }
                    state.event(event)?;
                }
                Row::Run(run) => state.run(run)?,
            }
        }
        state.finish_attempt()?;
        if state.target_cut.is_none() {
            state.ensure_cut(self.cut, state.last_time, "")?;
        }
        Ok((
            state.output,
            state.target_cut.ok_or("Missing V2 inherited cut")?,
        ))
    }
}

struct Attempt {
    turn: u64,
    step: u64,
    spans: Vec<Range<usize>>,
    stream: Stream,
    last_time: i64,
    terminal: bool,
    buffered: Vec<Event>,
}

impl Attempt {
    fn new(turn: u64, step: u64) -> Self {
        Self {
            turn,
            step,
            spans: Vec::new(),
            stream: Stream::default(),
            last_time: 0,
            terminal: false,
            buffered: Vec::new(),
        }
    }

    fn record(&mut self, first: usize, count: usize, last_time: i64) {
        if let Some(last) = self.spans.last_mut().filter(|span| span.end == first) {
            last.end += count;
        } else {
            self.spans.push(first..first + count);
        }
        self.last_time = last_time;
    }
}

struct Migration<'a> {
    header: &'a Header,
    source_cut: usize,
    target_cut: Option<usize>,
    output: Vec<String>,
    mapping: Vec<Option<usize>>,
    pending: Option<Attempt>,
    turn: Option<u64>,
    step: Option<u64>,
    splice_before: bool,
    last_time: i64,
}

fn generated(
    kind: &str,
    seq: usize,
    time: i64,
    data: impl serde::Serialize,
) -> Result<Event, String> {
    let mut row = Fields::new();
    set(&mut row, "type", kind)?;
    set(&mut row, "seq", seq)?;
    set(&mut row, "time", time)?;
    set(&mut row, "data", data)?;
    Ok(Event {
        kind: kind.to_owned(),
        seq,
        time,
        row,
    })
}

impl Migration<'_> {
    fn ensure_cut(&mut self, origin: usize, time: i64, kind: &str) -> Result<(), String> {
        if self.target_cut.is_some() || origin < self.source_cut {
            return Ok(());
        }
        self.target_cut = Some(self.output.len());
        if origin != self.source_cut || kind != "session/end-seed" {
            let marker = generated(
                "session/end-seed",
                self.output.len(),
                time,
                serde_json::json!({"inherited":true}),
            )?;
            self.push(marker.row)?;
        }
        Ok(())
    }

    fn push(&mut self, row: Fields) -> Result<(), String> {
        self.output
            .push(serde_json::to_string(&row).map_err(|error| error.to_string())?);
        Ok(())
    }

    fn emit(&mut self, mut event: Event, source: bool) -> Result<(), String> {
        if source
            && self.header.seeded
            && event.seq == self.source_cut
            && event.kind == "session/end-seed"
        {
            set(
                &mut event.row,
                "data",
                serde_json::json!({"inherited":true}),
            )?;
        }
        self.ensure_cut(event.seq, event.time, &event.kind)?;
        let target = self.output.len();
        if source {
            self.mapping[event.seq] = Some(target);
        }
        super::v3_rows::remap_references(&mut event.row, &event.kind, ["start", "end"], |seq| {
            self.mapping.get(seq).copied().flatten()
        })?;
        set(&mut event.row, "seq", target)?;
        self.push(event.row)
    }

    fn flush_buffer(&mut self, attempt: &mut Attempt) -> Result<(), String> {
        for event in attempt.buffered.drain(..) {
            self.emit(event, true)?;
        }
        Ok(())
    }

    fn finish_attempt(&mut self) -> Result<(), String> {
        let Some(mut attempt) = self.pending.take() else {
            return Ok(());
        };
        let last = attempt.spans.last().ok_or("Missing V1 attempt chunks")?.end - 1;
        let mut data = Fields::new();
        set(&mut data, "turn", attempt.turn)?;
        set(&mut data, "step", attempt.step)?;
        set(
            &mut data,
            "stream",
            std::mem::take(&mut attempt.stream).serialize()?,
        )?;
        self.emit(
            generated("assistant/attempt", last, attempt.last_time, data)?,
            false,
        )?;
        self.flush_buffer(&mut attempt)
    }

    fn check_cut(&self, first: usize, member: usize) -> Result<(), String> {
        if (first < self.source_cut) != (member < self.source_cut) {
            return Err("Inherited V1 cut splits one assistant attempt".into());
        }
        Ok(())
    }

    fn take_attempt(&mut self, turn: u64, step: u64, seq: usize) -> Result<Attempt, String> {
        if self
            .pending
            .as_ref()
            .is_some_and(|a| a.terminal || a.turn != turn || a.step != step)
        {
            self.finish_attempt()?;
        }
        let mut attempt = self
            .pending
            .take()
            .unwrap_or_else(|| Attempt::new(turn, step));
        self.flush_buffer(&mut attempt)?;
        self.check_cut(attempt.spans.first().map_or(seq, |span| span.start), seq)?;
        Ok(attempt)
    }

    fn run(&mut self, run: Run) -> Result<(), String> {
        self.splice_before = false;
        self.last_time = run.last_time();
        let mut attempt = self.take_attempt(run.turn, run.step, run.first)?;
        self.check_cut(run.first, run.first + run.len() - 1)?;
        attempt.record(run.first, run.len(), run.last_time());
        attempt.stream.packed(run.packed);
        self.pending = Some(attempt);
        Ok(())
    }

    fn message(&mut self, mut event: Event, mut data: Fields) -> Result<(), String> {
        let turn = count(&data, "turn")?;
        let step = count(&data, "step")?;
        let references = event.row.shift_remove("sourceEventSeqs");
        let sources = references
            .as_ref()
            .map(|raw| {
                serde_json::from_str::<Vec<usize>>(raw.get()).map_err(|error| error.to_string())
            })
            .transpose()?;
        let different = self
            .pending
            .as_ref()
            .is_some_and(|a| a.turn != turn || a.step != step);
        let records = if different || sources.as_ref().is_some_and(Vec::is_empty) {
            self.finish_attempt()?;
            Vec::new()
        } else if let Some(sources) = sources {
            let mut attempt = self
                .pending
                .take()
                .ok_or("V1 assistant message cites no pending attempt")?;
            if !attempt.spans.iter().cloned().flatten().eq(sources) {
                return Err(
                    "V1 assistant message chunk references are not one complete ordered attempt"
                        .into(),
                );
            }
            self.check_cut(attempt.spans[0].start, event.seq)?;
            self.flush_buffer(&mut attempt)?;
            attempt.stream.serialize()?
        } else if self.pending.is_some() {
            return Err("V1 assistant message does not cite its complete attempt".into());
        } else {
            Vec::new()
        };
        set(&mut data, "stream", records)?;
        set(&mut event.row, "data", data)?;
        self.emit(event, true)
    }

    fn event(&mut self, mut event: Event) -> Result<(), String> {
        let mut data = event.data()?;
        event.admit(&data)?;
        if event.kind == "turn/start" {
            let turn = count(&data, "turn")?;
            if let Some(open) = self.turn {
                if self.step.is_some() || !self.splice_before || turn != open + 1 {
                    return Err("V1 turn/start does not close the prior turn".into());
                }
                self.finish_attempt()?;
                self.emit(
                    generated(
                        "turn/end",
                        event.seq,
                        event.time,
                        serde_json::json!({"turn":open,"reason":{"kind":"interrupted"}}),
                    )?,
                    false,
                )?;
            }
            self.turn = Some(turn);
            self.step = None;
        } else if event.kind == "turn/end" {
            self.turn = None;
            self.step = None;
        } else if event.kind == "step/start" {
            self.step = Some(count(&data, "step")?);
        } else if event.kind == "step/end" {
            self.step = None;
        }
        self.splice_before = event.kind == "agent/inbox/spliced"
            && is(&data, "target", "next-turn")
            && read::<Vec<Box<RawValue>>>(&data, "inserted").is_ok_and(|list| !list.is_empty());
        self.last_time = event.time;

        match event.kind.as_str() {
            "session-log-deepseek/delivery-accepted" => {
                if read::<f64>(&data, "sessionFormatVersion") == Ok(1.0) {
                    let inherited = self.header.parent.is_some() && event.seq < self.source_cut;
                    if !inherited && nonempty(&data, "sessionId")? != self.header.id {
                        return Err("V1 delivery marker names the wrong Session".into());
                    }
                }
            }
            "user/message" => {
                let source = child(&data, "source")?;
                if is(&source, "kind", "goal") {
                    if let Some(change) = source.get("change") {
                        object(change)?;
                        self.emit(
                            generated("goal/change", event.seq, event.time, change)?,
                            false,
                        )?;
                        set(
                            &mut data,
                            "source",
                            serde_json::json!({"kind":"plugin","plugin":"goal"}),
                        )?;
                        set(&mut event.row, "data", data)?;
                        return self.emit(event, true);
                    }
                }
            }
            "assistant/chunk" => {
                let mut attempt =
                    self.take_attempt(count(&data, "turn")?, count(&data, "step")?, event.seq)?;
                attempt.terminal = attempt
                    .stream
                    .chunk(event.time, required(&data, "chunk")?)?;
                attempt.record(event.seq, 1, event.time);
                self.pending = Some(attempt);
                return Ok(());
            }
            "assistant/message" => return self.message(event, data),
            "turn/end" | "step/end" | "llm/retry" | "llm/retry-started" => {
                self.finish_attempt()?;
                return self.emit(event, true);
            }
            _ => {}
        }
        if let Some(attempt) = &mut self.pending {
            attempt.buffered.push(event);
            Ok(())
        } else {
            self.emit(event, true)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn fixture() -> Vec<u8> {
        let rows = [
            json!({"type":"turn/start","seq":0,"time":1,"data":{"turn":1}}),
            json!({"type":"step/start","seq":1,"time":2,"data":{"turn":1,"step":1}}),
            json!({"type":"text-chunks","seq0":2,"time0":4,"data":{
                "turn":1,"step":1,"index":0,"dt":[1],"texts":["a","b"]
            }}),
            json!({"type":"feedback/record","seq":4,"time":5,"data":{"text":"interleaved"}}),
            json!({"type":"assistant/chunk","seq":5,"time":7,"data":{
                "turn":1,"step":1,"chunk":{"type":"text-delta","index":0,"text":"c"}
            }}),
            json!({"type":"assistant/message","seq":6,"time":8,"surfaceOp":"append",
                "sourceEventSeqs":[2,3,5],"data":{"turn":1,"step":1,"message":{
                    "role":"assistant","id":"model-message","source":{"kind":"model","provider":"mock","model":"mock"},
                    "content":[{"type":"text","text":"abc"}]
                }}
            }),
            json!({"type":"command/run","seq":7,"time":9,"data":{
                "commandId":"command","name":"command","source":{"kind":"user"}
            }}),
            json!({"type":"command/done","seq":8,"time":9,"data":{
                "commandId":"command","kind":"success","sourceEventSeq":6
            }}),
        ];
        rows.iter()
            .map(|row| format!("{row}\n"))
            .collect::<String>()
            .into_bytes()
    }

    fn decode_fixture(body: &[u8], cut: usize) -> Result<V1Log, String> {
        let mut decoder = V1Decoder::new(cut);
        let mut rows = crate::session_generation::historical_input::JsonlRows::default();
        rows.write(body, |raw| decoder.push(serde_json::from_str(raw.get()).map_err(|e| e.to_string())))?;
        decoder.finish()
    }

    #[test]
    fn folds_packed_and_raw_chunks_and_remaps_references() {
        let header = Header {
            version: 4,
            stored_version: 1,
            id: WireText::from("example"),
            created_at: 0,
            cwd: None,
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        };
        let input = fixture();
        let (rows, cut) = decode_fixture(&input, 0)
            .unwrap()
            .into_v2(&header)
            .unwrap();
        let events: Vec<Value> = rows
            .iter()
            .map(|row| serde_json::from_str(row).unwrap())
            .collect();
        assert_eq!(cut, 0);
        assert_eq!(events[2]["data"]["text"], "interleaved");
        assert_eq!(
            events[3]["data"]["stream"],
            json!([{
                "type":"text-chunks","time0":4,"index":0,"dt":[1,2],"texts":["a","b","c"]
            }])
        );
        assert!(events[3].get("sourceEventSeqs").is_none());
        assert_eq!(events[5]["data"]["sourceEventSeq"], 3);

        let seeded = Header {
            seeded: true,
            ..header
        };
        let split = decode_fixture(&input, 3)
            .unwrap()
            .into_v2(&seeded)
            .unwrap_err();
        assert!(split.contains("splits one assistant attempt"));
    }
}
