// Differential runner for the Windows source/port comparison.
use ported_runtime::remote_details::CODES;
use ported_runtime::remote_failure::{RemoteFailure, RemotePacket};
use serde::Serialize;

#[derive(Serialize)]
struct Observed {
    forwarded: String,
    typed: Option<String>,
}

fn main() {
    let input: Vec<RemotePacket> = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    let records: Vec<_> = input
        .into_iter()
        .map(|packet| {
            let forwarded = serde_json::to_string(&packet).unwrap();
            let typed = packet.known_details().ok().flatten().map(|failure| {
                RemoteFailure {
                    message: packet.message,
                    failure,
                }
                .into_ipc()
            });
            Observed { forwarded, typed }
        })
        .collect();
    serde_json::to_writer(std::io::stdout().lock(), &(CODES, records)).unwrap();
}
