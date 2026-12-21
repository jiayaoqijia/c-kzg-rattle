// Copyright 2026 The c-kzg-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Runs the public test vectors for blobs and their cells: the `kzg` folder of
// ethereum/cryptography-specs, which the consensus specs have too.

mod blobs;
mod files;
mod inputs;
mod tally;

use c_kzg::{CellProver, Setup};
use std::env;
use std::process::ExitCode;
use tally::Tally;

const USAGE: &str = "usage: vector_test TRUSTED_SETUP FOLDER...";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().collect();
    if arguments.len() < 3 {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    }
    let bytes = files::read(&arguments[1]).unwrap_or_default();
    let text = String::from_utf8(bytes).unwrap_or_default();
    let setup = match Setup::from_json_text(&text, true) {
        Ok(setup) => setup,
        Err(error) => {
            eprintln!("{}: {error:?}", arguments[1]);
            return ExitCode::FAILURE;
        }
    };
    let prover = CellProver::new(&setup);
    let mut tally = Tally::new();
    for folder in &arguments[2..] {
        blobs::run(folder, &setup, &prover, &mut tally);
    }
    tally.print();
    if tally.failed() == 0 && tally.passed() > 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
