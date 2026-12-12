
#[allow(dead_code)]
#[path = "/Volumes/Backup/dsh-rust-port/desktop/src/mandatory_policy_contract.rs"]
mod policy;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    println!("{}", policy::next_delay(args[0].parse().unwrap(), args[1].parse().unwrap(),
        args[2].parse().unwrap(), args[3].parse().unwrap(), args[4].parse().unwrap()));
}
