#![allow(non_snake_case)]
#[path = "/Volumes/Backup/dsh-rust-port/first-pass/65b2559849146af73ff6a3c9f16e115221fcd010af222375196a826b20585985/runtime/packages/fs/fs-local/src/win32.ts/functions.rs"] mod fsErrnoCode;
#[path = "/Volumes/Backup/dsh-rust-port/first-pass/65b2559849146af73ff6a3c9f16e115221fcd010af222375196a826b20585985/runtime/packages/session/session-persistence-jsonl/src/win32.ts/functions.rs"] mod jsonlErrnoCode;
#[path = "/Volumes/Backup/dsh-rust-port/first-pass/65b2559849146af73ff6a3c9f16e115221fcd010af222375196a826b20585985/runtime/packages/experimental/hook-protocol/src/merge.ts/functions.rs"] mod decisionForRank;
#[path = "/Volumes/Backup/dsh-rust-port/first-pass/65b2559849146af73ff6a3c9f16e115221fcd010af222375196a826b20585985/runtime/packages/session/session-persistence-sqlite/src/win32.ts/functions.rs"] mod sqliteErrnoCode;
#[path = "/Volumes/Backup/dsh-rust-port/first-pass/65b2559849146af73ff6a3c9f16e115221fcd010af222375196a826b20585985/runtime/packages/subagent/subagent-claude-code/src/run.ts/functions.rs"] mod sdkFailureCategory;

fn main() {
    use std::io::Read;
    let mut arg = String::new();
    std::io::stdin().read_to_string(&mut arg).unwrap();
    let result = match std::env::args().nth(1).as_deref() {
        Some("fsErrnoCode") => fsErrnoCode::f_errnoCode(arg.parse::<f64>().unwrap()),
        Some("jsonlErrnoCode") => jsonlErrnoCode::f_errnoCode(arg.parse::<f64>().unwrap()),
        Some("decisionForRank") => decisionForRank::f_decisionForRank(arg.parse::<f64>().unwrap()),
        Some("sqliteErrnoCode") => sqliteErrnoCode::f_errnoCode(arg.parse::<f64>().unwrap()),
        Some("sdkFailureCategory") => sdkFailureCategory::f_sdkFailureCategory(&arg.split_whitespace().map(|code| code.parse::<u16>().unwrap()).collect::<Vec<_>>()),
        _ => unreachable!(),
    };
    print!("{}", String::from_utf16(&result).unwrap());
}
