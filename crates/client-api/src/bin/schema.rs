use client_api::Resources;
use schemars::schema_for;

fn main() {
    let schema = schema_for!(Resources);

    println!("{}", serde_json::to_string_pretty(&schema).unwrap());
}
