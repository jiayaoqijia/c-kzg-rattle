// Copyright 2026 The c-kzg-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Commits to a blob, checks a proof of it, and gets the blob back from half of its cells.

use c_kzg::{BYTES_PER_BLOB, CELLS_PER_EXT_BLOB, Error, KzgSettings};
use std::io::{Write, stdout};
use std::process::ExitCode;
use std::{env, fs};

/// Bytes that stay below the modulus: the first of each 32 is zero.
fn make_blob() -> Vec<u8> {
    let mut blob = Vec::with_capacity(BYTES_PER_BLOB);
    for i in 0..BYTES_PER_BLOB {
        blob.push(if i % 32 == 0 { 0 } else { (i % 251) as u8 });
    }
    blob
}

fn run(text: &str) -> Result<bool, Error> {
    let settings = KzgSettings::from_json_text(text, true)?;
    let blob = make_blob();
    let commitment = settings.blob_to_kzg_commitment(&blob)?;
    let proof = settings.compute_blob_kzg_proof(&blob, &commitment)?;
    let is_valid = settings.verify_blob_kzg_proof(&blob, &commitment, &proof)?;
    print(&format!("the blob belongs to its commitment: {is_valid}\n"));

    // The second half of the cells is enough.
    let (cells, proofs) = settings.compute_cells_and_kzg_proofs(&blob)?;
    let mut indices: Vec<u64> = Vec::new();
    let mut half: Vec<&[u8]> = Vec::new();
    for i in CELLS_PER_EXT_BLOB / 2..CELLS_PER_EXT_BLOB {
        if let Some(cell) = cells.get(i) {
            indices.push(i as u64);
            half.push(cell.as_slice());
        }
    }
    let half_proofs = proofs.get(CELLS_PER_EXT_BLOB / 2..).unwrap_or(&[]);
    let commitments = vec![commitment; half.len()];
    // First this check, since recovery doesn't ask whether the cells belong together.
    let are_valid =
        settings.verify_cell_kzg_proof_batch(&commitments, &indices, &half, half_proofs)?;
    print(&format!("64 cells belong to it: {are_valid}\n"));
    let (all, all_proofs) = settings.recover_cells_and_kzg_proofs(&indices, &half)?;
    let is_same = all == cells && all_proofs == proofs;
    print(&format!("they give all 128 cells and proofs: {is_same}\n"));

    let mut other = blob;
    if let Some(byte) = other.get_mut(31) {
        *byte ^= 1;
    }
    let is_other_valid = settings.verify_blob_kzg_proof(&other, &commitment, &proof)?;
    print(&format!("another blob belongs to it: {is_other_valid}\n"));
    Ok(is_valid && are_valid && is_same && !is_other_valid)
}

/// Unlike `println!`, this doesn't panic if nobody reads the text.
fn print(text: &str) {
    let _ = stdout().write_all(text.as_bytes());
}

pub fn main() -> ExitCode {
    // The first one is the program's own name.
    let mut arguments = env::args_os();
    arguments.next();
    let Some(path) = arguments.next() else {
        print("usage: example TRUSTED_SETUP\n");
        return ExitCode::FAILURE;
    };
    let Ok(text) = fs::read_to_string(&path) else {
        print("can't read the trusted setup\n");
        return ExitCode::FAILURE;
    };
    match run(&text) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            print(&format!("{error:?}\n"));
            ExitCode::FAILURE
        }
    }
}
