mod cli;
mod commands;

use clap::Parser;
use serde_json::{json, Value};

fn main() {
    let cli = cli::Cli::parse();
    let exit_code = match cli.into_request().and_then(commands::execute) {
        Ok(response) => {
            let exit_code = response
                .get("valid")
                .and_then(serde_json::Value::as_bool)
                .map(|valid| i32::from(!valid))
                .unwrap_or(0);
            print_json(response);
            exit_code
        }
        Err(error) => {
            print_json(json!({ "ok": false, "error": error }));
            2
        }
    };
    std::process::exit(exit_code);
}

fn print_json(value: Value) {
    match serde_json::to_string_pretty(&value) {
        Ok(text) => println!("{text}"),
        Err(error) => println!("{{\"ok\":false,\"error\":{error:?}}}"),
    }
}
