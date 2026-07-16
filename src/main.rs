//! Binary entry point for the static ABI decoder.

mod cli;
mod decode;
mod hex;

use std::process::ExitCode;

fn main() -> ExitCode {
    match cli::run(std::env::args().skip(1)) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("abidec: {err}");
            ExitCode::from(err.code())
        }
    }
}
