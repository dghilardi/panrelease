mod wasm_utils;
mod cli_io;
pub mod system;
pub mod engine;
mod project;
mod args;
mod package;
mod runner;
mod parser;
mod utils;
mod git;
mod changelog;
pub mod conf;
mod init;
mod skill;

use anyhow::Context;
use wasm_bindgen::prelude::*;
use serde::{Serialize, Deserialize};
use crate::system::NodeJsSystem;
use crate::wasm_utils::set_panic_hook;

#[wasm_bindgen]
#[derive(Serialize, Deserialize)]
pub struct ReifyRunArgs {
    cli_args: Vec<String>
}

#[wasm_bindgen]
pub fn run(js_args: js_sys::Array) -> i32 {
    set_panic_hook();

    let args: Vec<String> = js_args.iter()
        .filter_map(|el| el.as_string())
        .collect();

    match engine::run::<_, _, NodeJsSystem>(args).context("Error running panrelease") {
        Ok(()) => 0,
        Err(error) => {
            if let Some(error) = error.downcast_ref::<clap::Error>() {
                let message = error.to_string();
                if error.use_stderr() {
                    cli_io::stderr(&message);
                } else {
                    cli_io::stdout(&message);
                }
                return error.exit_code();
            }
            cli_io::stderr(&format!("{error:?}\n"));
            1
        }
    }
}
