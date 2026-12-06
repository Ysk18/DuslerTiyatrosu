//! Prints the OpenAPI document, or writes it to the path given as the only argument. `yarn
//! api:generate` passes `contracts/openapi.json`: Yarn's own shell cuts a `>` redirect after
//! 128 KiB, and the contract is larger than that.

fn main() -> std::io::Result<()> {
    let json = api::openapi::document()
        .to_pretty_json()
        .expect("OpenAPI document serializes to JSON");
    match std::env::args_os().nth(1) {
        Some(path) => std::fs::write(path, format!("{json}\n")),
        None => {
            println!("{json}");
            Ok(())
        }
    }
}
