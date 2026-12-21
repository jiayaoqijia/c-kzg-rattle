// Copyright 2026 The c-kzg-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark of `bench/src/main.rs`, by the Rust crate `c-kzg`.

use c_kzg::{ethereum_kzg_settings, Blob, Bytes48, Cell, KzgSettings};
use std::hint::black_box;
use std::time::Instant;

fn time<T>(name: &str, runs: usize, f: impl Fn() -> T) {
    let mut best = u64::MAX;
    for _ in 0..runs {
        let start = Instant::now();
        black_box(f());
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{:<48} {:>10} us", name, best / 1000);
}

fn make_blob(seed: u64) -> Blob {
    let mut blob = Vec::new();
    let mut state = seed;
    for i in 0..131_072 {
        state = state.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
        let byte = (state >> 56) as u8;
        blob.push(if i % 32 == 0 { byte & 0x3f } else { byte });
    }
    Blob::from_bytes(&blob).unwrap()
}

fn run(settings: &KzgSettings) {
    let blobs: Vec<Blob> = (1..7).map(make_blob).collect();
    let commitments: Vec<Bytes48> =
        blobs.iter().map(|b| settings.blob_to_kzg_commitment(b).unwrap().to_bytes()).collect();
    let proofs: Vec<Bytes48> = (0..6)
        .map(|i| settings.compute_blob_kzg_proof(&blobs[i], &commitments[i]).unwrap().to_bytes())
        .collect();
    let (cells, cell_proofs) = settings.compute_cells_and_kzg_proofs(&blobs[0]).unwrap();
    time("blob_to_kzg_commitment", 10, || settings.blob_to_kzg_commitment(&blobs[0]));
    time("compute_blob_kzg_proof", 10, || settings.compute_blob_kzg_proof(&blobs[0], &commitments[0]));
    time("verify_blob_kzg_proof", 10, || {
        settings.verify_blob_kzg_proof(&blobs[0], &commitments[0], &proofs[0])
    });
    time("verify_blob_kzg_proof_batch, 6 blobs", 10, || {
        settings.verify_blob_kzg_proof_batch(&blobs, &commitments, &proofs)
    });
    time("compute_cells", 10, || settings.compute_cells(&blobs[0]));
    time("compute_cells_and_kzg_proofs", 5, || settings.compute_cells_and_kzg_proofs(&blobs[0]));
    let same = vec![commitments[0]; 128];
    let indices: Vec<u64> = (0..128).collect();
    let cells: Vec<Cell> = cells.to_vec();
    let cell_proofs: Vec<Bytes48> = cell_proofs.iter().map(|proof| proof.to_bytes()).collect();
    assert!(settings.verify_cell_kzg_proof_batch(&same, &indices, &cells, &cell_proofs).unwrap());
    time("verify_cell_kzg_proof_batch, 128 cells", 10, || {
        settings.verify_cell_kzg_proof_batch(&same, &indices, &cells, &cell_proofs)
    });
    time("recover_cells_and_kzg_proofs, from 64 cells", 5, || {
        settings.recover_cells_and_kzg_proofs(&indices[64..], &cells[64..])
    });
}

fn main() {
    // 0 needs no table. 8 is what the crate's documentation suggests for proofs of cells.
    for precompute in [0, 8] {
        println!("c-kzg 2.1.8, precompute {precompute}");
        run(ethereum_kzg_settings(precompute));
    }
}
