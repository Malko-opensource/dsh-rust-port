use ported_runtime::desktop_backend as backend;
#[path = "../src/desktop_backend/scenarios.rs"]
mod scenarios;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    println!("{}", scenarios::traces().await);
}
