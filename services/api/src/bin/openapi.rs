//! Prints the OpenAPI document. Used by `yarn api:generate`.

fn main() {
    let json = api::openapi::document()
        .to_pretty_json()
        .expect("OpenAPI document serializes to JSON");
    println!("{json}");
}
