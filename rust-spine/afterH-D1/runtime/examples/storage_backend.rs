use ported_runtime::sqlite_storage::{Database, JournalMode, StorageError, Unit};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::HashMap, io};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", tag = "op")]
enum Operation {
    Open {
        handle: String,
        name: String,
        version: i64,
        compatible: Vec<i64>,
        tables: Vec<String>,
        global: bool,
    },
    Put {
        handle: String,
        table: String,
        key: String,
        value: Box<serde_json::value::RawValue>,
    },
    Delete {
        handle: String,
        table: String,
        key: String,
    },
    DeleteMany {
        handle: String,
        table: String,
        keys: Vec<String>,
    },
    Global {
        handle: String,
        value: Box<serde_json::value::RawValue>,
    },
    Load {
        handle: String,
    },
    Stamp {
        name: String,
    },
    Close {
        handle: String,
    },
    Shutdown,
}
#[derive(Deserialize)]
struct Case {
    path: String,
    mode: String,
    ops: Vec<Operation>,
}

fn observe(error: StorageError) -> Value {
    if let Some(code) = error.code {
        json!({"storage":code,"message":error.message})
    } else if error.message.starts_with("kv ") {
        json!({"caller":error.message})
    } else {
        json!({"failed":true})
    }
}
fn scenario(case: Case) -> Vec<Value> {
    let db = match Database::open(&case.path, JournalMode::parse(&case.mode).unwrap()) {
        Ok(db) => db,
        Err(e) => return vec![observe(e)],
    };
    let mut handles = HashMap::<String, Unit>::new();
    let mut results = vec![Value::Null];
    for op in case.ops {
        let result = (|| -> Result<Value, StorageError> {
            match op {
                Operation::Open {
                    handle,
                    name,
                    version,
                    compatible,
                    tables,
                    global,
                } => {
                    let tables: Vec<&str> = tables.iter().map(String::as_str).collect();
                    handles.insert(
                        handle,
                        db.open_unit(&name, version, &compatible, &tables, global)?,
                    );
                }
                Operation::Put {
                    handle,
                    table,
                    key,
                    value,
                } => handles[&handle].put_record(&table, &key, &value)?,
                Operation::Delete { handle, table, key } => {
                    handles[&handle].delete_record(&table, &key)?
                }
                Operation::DeleteMany {
                    handle,
                    table,
                    keys,
                } => handles[&handle].delete_records(&table, &keys)?,
                Operation::Global { handle, value } => handles[&handle].set_global(&value)?,
                Operation::Load { handle } => {
                    return Ok(serde_json::to_value(handles[&handle].load_all()?).unwrap())
                }
                Operation::Stamp { name } => {
                    let conn = Connection::open(&case.path)?;
                    let stamp: i64 =
                        conn.query_row("SELECT version FROM units WHERE name = ?", [name], |r| {
                            r.get(0)
                        })?;
                    return Ok(json!(stamp));
                }
                Operation::Close { handle } => handles[&handle].close()?,
                Operation::Shutdown => db.close()?,
            }
            Ok(Value::Null)
        })();
        results.push(result.unwrap_or_else(observe));
    }
    results
}
fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    serde_json::to_writer(
        io::stdout().lock(),
        &cases.into_iter().map(scenario).collect::<Vec<_>>(),
    )
    .unwrap();
}
