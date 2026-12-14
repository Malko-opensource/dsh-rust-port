use super::{
    object, read, set, text,
    v2_rows::fields,
    v4_admission::{child, count},
    Fields, RawValue, WireText,
};

const SAFE_INT: i64 = 9_007_199_254_740_991;

pub(super) fn time(value: f64) -> Result<i64, String> {
    if !value.is_finite()
        || value.fract() != 0.0
        || value.abs() > SAFE_INT as f64
        || (value == 0.0 && value.is_sign_negative())
    {
        return Err("Invalid historical Session timestamp".into());
    }
    Ok(value as i64)
}

#[derive(PartialEq, Eq)]
struct Delta {
    kind: &'static str,
    index: u64,
    tool: Option<(WireText, Option<WireText>)>,
}

pub(super) struct Packed {
    delta: Delta,
    first_time: i64,
    last_time: i64,
    gaps: Vec<i64>,
    members: Vec<WireText>,
}

impl Packed {
    fn serialize(self) -> Result<Fields, String> {
        let mut row = Fields::new();
        set(&mut row, "type", self.delta.kind)?;
        set(&mut row, "time0", self.first_time)?;
        set(&mut row, "index", self.delta.index)?;
        set(&mut row, "dt", self.gaps)?;
        if let Some((id, name)) = self.delta.tool {
            set(&mut row, "id", id)?;
            if let Some(name) = name {
                set(&mut row, "name", name)?;
            }
            set(&mut row, "args", self.members)?;
        } else {
            set(&mut row, "texts", self.members)?;
        }
        Ok(row)
    }
}

pub(super) struct Run {
    pub(super) first: usize,
    pub(super) turn: u64,
    pub(super) step: u64,
    pub(super) packed: Packed,
}

impl Run {
    pub(super) fn decode(row: &Fields, kind: &str) -> Result<Self, String> {
        fields(
            row,
            &["type", "seq0", "time0", "data"],
            &[],
            "V1 packed run",
        )?;
        let data = child(row, "data")?;
        let (kind, values) = match kind {
            "text-chunks" => ("text-chunks", "texts"),
            "reasoning-chunks" => ("reasoning-chunks", "texts"),
            "tool-call-chunks" => ("tool-call-chunks", "args"),
            _ => return Err("Unknown V1 run type".into()),
        };
        let tool = if kind == "tool-call-chunks" {
            fields(
                &data,
                &["turn", "step", "index", "id", "dt", "args"],
                &["name"],
                kind,
            )?;
            let id: WireText = read(&data, "id")?;
            if id.0.is_empty() {
                return Err("Empty V1 packed tool id".into());
            }
            let name = data
                .contains_key("name")
                .then(|| read(&data, "name"))
                .transpose()?;
            Some((id, name))
        } else {
            fields(&data, &["turn", "step", "index", "dt", "texts"], &[], kind)?;
            None
        };
        let first = count(row, "seq0")?;
        let first_time = time(read(row, "time0")?)?;
        let members: Vec<WireText> = read(&data, values)?;
        let gaps: Vec<f64> = read(&data, "dt")?;
        if members.is_empty()
            || gaps.len() != members.len() - 1
            || first
                .checked_add(gaps.len() as u64)
                .is_none_or(|last| last > SAFE_INT as u64)
        {
            return Err("Invalid V1 packed member count".into());
        }
        let mut last_time = first_time;
        let gaps = gaps
            .into_iter()
            .map(|gap| {
                let gap = time(gap)?;
                last_time += gap;
                if !(-SAFE_INT..=SAFE_INT).contains(&last_time) {
                    return Err("V1 packed timestamp exceeds safe integer range".into());
                }
                Ok(gap)
            })
            .collect::<Result<_, String>>()?;
        Ok(Self {
            first: usize::try_from(first).map_err(|error| error.to_string())?,
            turn: count(&data, "turn")?,
            step: count(&data, "step")?,
            packed: Packed {
                delta: Delta {
                    kind,
                    index: count(&data, "index")?,
                    tool,
                },
                first_time,
                last_time,
                gaps,
                members,
            },
        })
    }

    pub(super) fn len(&self) -> usize {
        self.packed.members.len()
    }
    pub(super) fn last_time(&self) -> i64 {
        self.packed.last_time
    }
}

enum Record {
    Packed(Packed),
    Chunk { time: i64, chunk: Box<RawValue> },
}

#[derive(Default)]
pub(crate) struct Stream(Vec<Record>);

impl Stream {
    pub(crate) fn chunk(&mut self, timestamp: i64, raw: &RawValue) -> Result<bool, String> {
        let chunk = object(raw)?;
        let kind: String = read(&chunk, "type")?;
        let (delta, value) = match kind.as_str() {
            "text-delta" => (Some(("text-chunks", None)), text(&chunk, "text")),
            "reasoning-delta" => (Some(("reasoning-chunks", None)), text(&chunk, "text")),
            "tool-call-delta" => {
                let id: WireText = read(&chunk, "id")?;
                let name: Option<WireText> = chunk
                    .contains_key("name")
                    .then(|| read(&chunk, "name"))
                    .transpose()?;
                let value: WireText = read(&chunk, "argumentsDelta")?;
                if id.0.is_empty() || name.as_ref().is_some_and(|name| name.0.is_empty()) {
                    count(&chunk, "index")?;
                    (None, None)
                } else {
                    (Some(("tool-call-chunks", Some((id, name)))), Some(value))
                }
            }
            "block-start" | "block-end" | "usage" | "finish" => (None, None),
            _ => return Err(format!("Unknown historical assistant chunk {kind}")),
        };
        if let Some((kind, tool)) = delta {
            let value = value.ok_or("Missing historical delta text")?;
            self.packed(Packed {
                delta: Delta {
                    kind,
                    index: count(&chunk, "index")?,
                    tool,
                },
                first_time: timestamp,
                last_time: timestamp,
                gaps: Vec::new(),
                members: vec![value],
            });
        } else {
            self.0.push(Record::Chunk {
                time: timestamp,
                chunk: raw.to_owned(),
            });
        }
        Ok(kind == "finish")
    }

    pub(super) fn packed(&mut self, record: Packed) {
        if let Some(Record::Packed(previous)) = self.0.last_mut() {
            let gap = record.first_time - previous.last_time;
            if previous.delta == record.delta && (-SAFE_INT..=SAFE_INT).contains(&gap) {
                previous.gaps.push(gap);
                previous.gaps.extend(record.gaps);
                previous.members.extend(record.members);
                previous.last_time = record.last_time;
                return;
            }
        }
        self.0.push(Record::Packed(record));
    }

    pub(crate) fn serialize(self) -> Result<Vec<Fields>, String> {
        self.0
            .into_iter()
            .map(|record| match record {
                Record::Packed(record) => record.serialize(),
                Record::Chunk { time, chunk } => {
                    let mut value = Fields::new();
                    set(&mut value, "type", "chunk")?;
                    set(&mut value, "time", time)?;
                    set(&mut value, "chunk", chunk)?;
                    Ok(value)
                }
            })
            .collect()
    }
}
