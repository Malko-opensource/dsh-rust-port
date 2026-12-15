use ported_runtime::{
    session_lease::{LeaseError, SessionWriteLease},
    wire::WireText,
};
use std::{
    io::{self, BufRead, Write},
    path::PathBuf,
};
fn main() {
    let mut args = std::env::args_os().skip(1);
    let directory = PathBuf::from(args.next().expect("session directory"));
    let mode = args.next().expect("hold or probe");
    let id = WireText("fixture".encode_utf16().collect());
    match SessionWriteLease::acquire(&directory, &id) {
        Err(LeaseError::Owned(_)) => println!("OWNED"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
        Ok(mut lease) => {
            println!("HELD");
            io::stdout().flush().unwrap();
            if mode == "hold" {
                let mut line = String::new();
                io::stdin().lock().read_line(&mut line).unwrap();
            }
            lease.release().unwrap();
            lease.release().unwrap();
        }
    }
}
