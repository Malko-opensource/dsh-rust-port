use ported_runtime::node_path::{generated, Flavor};
use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    key: Option<String>,
    windows: bool,
    args: Vec<Vec<u16>>,
}

fn main() {
    let cases: Vec<Case> = serde_json::from_reader(std::io::stdin().lock()).expect("read cases");
    let rows: Vec<Vec<u16>> = cases
        .iter()
        .map(|case| {
            let args: Vec<_> = case.args.iter().map(Vec::as_slice).collect();
            let flavor = if case.windows {
                Flavor::Windows
            } else {
                Flavor::Posix
            };
            match &case.key {
                Some(key) => generated::invoke(key, flavor, &args).expect("unknown generated call"),
                None => flavor.join(&args),
            }
        })
        .collect();
    serde_json::to_writer(std::io::stdout().lock(), &rows).expect("write results");
}
