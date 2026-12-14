use ported_runtime::host_faces::{lookup, HostFace};

fn main() {
    let ids: Vec<String> = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    let entries: Vec<_> = ids
        .iter()
        .map(|id| {
            lookup(id).map(|face| match face {
                HostFace::Namespace => vec![],
                HostFace::Plugin(apply) => {
                    apply();
                    vec!["apply"]
                }
            })
        })
        .collect();
    serde_json::to_writer(std::io::stdout().lock(), &entries).unwrap();
}
