// Copyright 2026 The c-kzg-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the library, on one core. `bench/rust` times the Rust crate `c-kzg` with the same blobs.

use c_kzg::{CellProver, Setup};
use std::hint::black_box;
use std::time::Instant;
use std::{env, fs};

/// Prints the shortest time of some runs, in microseconds.
fn time<T>(name: &str, runs: usize, f: impl Fn() -> T) {
    let mut best = u64::MAX;
    for _ in 0..runs {
        let start = Instant::now();
        black_box(f());
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{:<48} {:>10} us", name, best / 1000);
}

/// Bytes that look random, from a simple generator. The first of each 32 is below 64.
fn make_blob(seed: u64) -> Vec<u8> {
    let mut blob = Vec::new();
    let mut state = seed;
    for i in 0..131_072 {
        state = state.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
        let byte = (state >> 56) as u8;
        blob.push(if i % 32 == 0 { byte & 0x3f } else { byte });
    }
    blob
}

fn main() {
    let path = env::args().nth(1).expect("usage: bench TRUSTED_SETUP");
    let text = fs::read_to_string(path).unwrap();
    time("read the trusted setup, with all checks", 3, || Setup::from_json_text(&text, true));
    let setup = Setup::from_json_text(&text, true).unwrap();
    time("prepare the proofs for cells", 1, || CellProver::new(&setup));
    let prover = CellProver::new(&setup);

    let mut blobs: Vec<Vec<u8>> = Vec::new();
    let mut commitments: Vec<[u8; 48]> = Vec::new();
    let mut proofs: Vec<[u8; 48]> = Vec::new();
    for seed in 1..7 {
        let blob = make_blob(seed);
        let commitment = setup.blob_to_kzg_commitment(&blob).unwrap();
        proofs.push(setup.compute_blob_kzg_proof(&blob, &commitment).unwrap());
        commitments.push(commitment);
        blobs.push(blob);
    }
    let (cells, cell_proofs) = prover.compute_cells_and_kzg_proofs(&setup, &blobs[0]).unwrap();

    time("blob_to_kzg_commitment", 10, || setup.blob_to_kzg_commitment(&blobs[0]));
    time("compute_blob_kzg_proof", 10, || {
        setup.compute_blob_kzg_proof(&blobs[0], &commitments[0])
    });
    time("verify_blob_kzg_proof", 10, || {
        setup.verify_blob_kzg_proof(&blobs[0], &commitments[0], &proofs[0])
    });
    let mut slices: Vec<&[u8]> = Vec::new();
    for blob in &blobs {
        slices.push(blob.as_slice());
    }
    assert!(setup.verify_blob_kzg_proof_batch(&slices, &commitments, &proofs) == Ok(true));
    time("verify_blob_kzg_proof_batch, 6 blobs", 10, || {
        setup.verify_blob_kzg_proof_batch(&slices, &commitments, &proofs)
    });
    time("compute_cells", 10, || setup.compute_cells(&blobs[0]));
    time("compute_cells_and_kzg_proofs", 5, || {
        prover.compute_cells_and_kzg_proofs(&setup, &blobs[0])
    });

    let mut all: Vec<&[u8]> = Vec::new();
    let mut indices: Vec<u64> = Vec::new();
    let mut same: Vec<[u8; 48]> = Vec::new();
    for i in 0..128 {
        all.push(cells[i].as_slice());
        indices.push(i as u64);
        same.push(commitments[0]);
    }
    assert!(setup.verify_cell_kzg_proof_batch(&same, &indices, &all, &cell_proofs) == Ok(true));
    time("verify_cell_kzg_proof_batch, 128 cells", 10, || {
        setup.verify_cell_kzg_proof_batch(&same, &indices, &all, &cell_proofs)
    });
    time("recover_cells_and_kzg_proofs, from 64 cells", 5, || {
        prover.recover_cells_and_kzg_proofs(&setup, &indices[64..], &all[64..])
    });
}
