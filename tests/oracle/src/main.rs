// Copyright 2026 The c-kzg-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes test cases in the layout of ethereum/cryptography-specs, with the answers of the Rust
// crate `c-kzg`: `FOLDER/FUNCTION/NNNNN.yaml`.

use bls12_381::{G1Affine, G1Projective};
use c_kzg::{ethereum_kzg_settings, Blob, Bytes32, Bytes48, Cell, KzgSettings};
use std::fmt::Write;
use std::ops::Deref;
use std::{env, fs};

/// SplitMix64, by Sebastiano Vigna, in the public domain.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, limit: usize) -> usize {
        (self.next() % limit as u64) as usize
    }

    fn element(&mut self) -> [u8; 32] {
        let mut out = [0; 32];
        for part in out.chunks_mut(8) {
            part.copy_from_slice(&self.next().to_be_bytes());
        }
        out[0] &= 0x3f;
        out
    }

    /// Blobs of several kinds: random, small numbers, mostly zeros, and one value everywhere.
    fn blob(&mut self, kind: usize) -> Vec<u8> {
        let same = self.element();
        let mut out = Vec::new();
        for i in 0..4096 {
            out.extend(match kind % 4 {
                0 => self.element(),
                1 => {
                    let mut small = [0; 32];
                    small[31] = self.next() as u8;
                    small
                }
                2 if i % 500 != 3 => [0; 32],
                2 => self.element(),
                _ => same,
            });
        }
        out
    }
}

fn quoted(bytes: &[u8]) -> String {
    let mut out = String::from("'0x");
    for byte in bytes {
        write!(out, "{byte:02x}").unwrap();
    }
    out + "'"
}

fn list<T: Deref<Target = B>, B: AsRef<[u8]> + ?Sized>(items: &[T]) -> String {
    let items: Vec<String> = items.iter().map(|item| quoted((**item).as_ref())).collect();
    format!("[{}]", items.join(", "))
}

fn numbers(items: &[u64]) -> String {
    format!("{items:?}")
}

struct Out {
    folder: String,
    count: usize,
}

impl Out {
    fn case(&mut self, function: &str, fields: &[(&str, String)], output: Option<String>) {
        let mut text = String::from("input:\n");
        for (name, value) in fields {
            writeln!(text, "  {name}: {value}").unwrap();
        }
        writeln!(text, "output: {}", output.unwrap_or("null".to_string())).unwrap();
        let folder = format!("{}/{function}", self.folder);
        fs::create_dir_all(&folder).unwrap();
        fs::write(format!("{folder}/{:05}.yaml", self.count), text).unwrap();
        self.count += 1;
    }
}

fn blob(bytes: &[u8]) -> Blob {
    Blob::from_bytes(bytes).unwrap()
}

fn answer(result: Result<bool, c_kzg::Error>) -> Option<String> {
    result.ok().map(|valid| valid.to_string())
}

fn cells_and_proofs(cells: &[Cell], proofs: &[c_kzg::KzgProof]) -> String {
    let cells: Vec<Vec<u8>> = cells.iter().map(|cell| cell.to_bytes().to_vec()).collect();
    let proofs: Vec<Vec<u8>> = proofs.iter().map(|proof| proof.to_bytes().to_vec()).collect();
    format!("[{}, {}]", list(&cells), list(&proofs))
}

/// Spoils one bit.
fn spoil(random: &mut Random, bytes: &mut [u8]) {
    let at = random.below(bytes.len());
    bytes[at] ^= 1 << random.below(8);
}

/// Two wrong proofs that add up to twice the right one. A batch that gives both the same weight
/// takes them for right.
fn cancelling(proof: &Bytes48) -> [Bytes48; 2] {
    let point = G1Affine::from_compressed(proof).unwrap();
    let generator = G1Projective::generator();
    [generator + point, -generator + point]
        .map(|point| Bytes48::new(G1Affine::from(point).to_compressed()))
}

fn blobs(out: &mut Out, random: &mut Random, settings: &KzgSettings) {
    for i in 0..16 {
        let bytes = random.blob(i);
        let commitment = settings.blob_to_kzg_commitment(&blob(&bytes)).unwrap().to_bytes();
        let field = ("blob", quoted(&bytes));
        out.case("blob_to_kzg_commitment", &[field.clone()], Some(quoted(commitment.as_ref())));
        let z = random.element();
        let (proof, y) = settings.compute_kzg_proof(&blob(&bytes), &Bytes32::new(z)).unwrap();
        out.case(
            "compute_kzg_proof",
            &[field.clone(), ("z", quoted(&z))],
            Some(format!("[{}, {}]", quoted(proof.to_bytes().as_ref()), quoted(y.as_ref()))),
        );
        for spoiled in [false, true] {
            let (mut c, mut z, mut y, mut p) =
                (commitment.into_inner(), z, *y, proof.to_bytes().into_inner());
            if spoiled {
                match i % 4 {
                    0 => spoil(random, &mut c),
                    1 => spoil(random, &mut z),
                    2 => spoil(random, &mut y),
                    _ => spoil(random, &mut p),
                }
            }
            let result = settings.verify_kzg_proof(
                &Bytes48::new(c), &Bytes32::new(z), &Bytes32::new(y), &Bytes48::new(p),
            );
            let fields = [("commitment", quoted(&c)), ("z", quoted(&z)), ("y", quoted(&y)), ("proof", quoted(&p))];
            out.case("verify_kzg_proof", &fields, answer(result));
        }
        let proof = settings.compute_blob_kzg_proof(&blob(&bytes), &commitment).unwrap().to_bytes();
        out.case(
            "compute_blob_kzg_proof",
            &[field, ("commitment", quoted(commitment.as_ref()))],
            Some(quoted(proof.as_ref())),
        );
        for spoiled in [false, true] {
            let (mut b, mut p) = (bytes.clone(), proof.into_inner());
            if spoiled && i % 2 == 0 {
                spoil(random, &mut b);
            } else if spoiled {
                p = Bytes48::new(settings.compute_kzg_proof(&blob(&bytes), &Bytes32::new(z)).unwrap().0.to_bytes().into_inner()).into_inner();
            }
            let result = settings.verify_blob_kzg_proof(&blob(&b), &commitment, &Bytes48::new(p));
            let fields = [("blob", quoted(&b)), ("commitment", quoted(commitment.as_ref())), ("proof", quoted(&p))];
            out.case("verify_blob_kzg_proof", &fields, answer(result));
        }
    }
}

fn batches(out: &mut Out, random: &mut Random, settings: &KzgSettings) {
    for i in 0..8 {
        let mut bytes = Vec::new();
        let (mut commitments, mut proofs) = (Vec::new(), Vec::new());
        for kind in 0..i {
            let next = random.blob(kind);
            let commitment = settings.blob_to_kzg_commitment(&blob(&next)).unwrap().to_bytes();
            proofs.push(settings.compute_blob_kzg_proof(&blob(&next), &commitment).unwrap().to_bytes());
            commitments.push(commitment);
            bytes.push(next);
        }
        for spoiled in [false, true] {
            if spoiled && i >= 2 {
                proofs.swap(0, i - 1);
            }
            let all: Vec<Blob> = bytes.iter().map(|bytes| blob(bytes)).collect();
            let result = settings.verify_blob_kzg_proof_batch(&all, &commitments, &proofs);
            let fields = [("blobs", list(&bytes)), ("commitments", list(&commitments)), ("proofs", list(&proofs))];
            out.case("verify_blob_kzg_proof_batch", &fields, answer(result));
        }
    }
    for kind in 0..2 {
        let bytes = random.blob(kind);
        let commitment = settings.blob_to_kzg_commitment(&blob(&bytes)).unwrap().to_bytes();
        let proof = settings.compute_blob_kzg_proof(&blob(&bytes), &commitment).unwrap().to_bytes();
        let (commitments, proofs) = ([commitment; 2], cancelling(&proof));
        let all = [blob(&bytes), blob(&bytes)];
        let result = settings.verify_blob_kzg_proof_batch(&all, &commitments, &proofs);
        assert_eq!(result.as_ref().ok(), Some(&false));
        let bytes = [&bytes[..], &bytes[..]];
        let fields = [("blobs", list(&bytes)), ("commitments", list(&commitments)), ("proofs", list(&proofs))];
        out.case("verify_blob_kzg_proof_batch", &fields, answer(result));
    }
}

fn cells(out: &mut Out, random: &mut Random, settings: &KzgSettings) {
    let mut made = Vec::new();
    for i in 0..4 {
        let bytes = random.blob(i);
        let commitment = settings.blob_to_kzg_commitment(&blob(&bytes)).unwrap().to_bytes();
        let (cells, proofs) = settings.compute_cells_and_kzg_proofs(&blob(&bytes)).unwrap();
        out.case(
            "compute_cells_and_kzg_proofs",
            &[("blob", quoted(&bytes))],
            Some(cells_and_proofs(&cells[..], &proofs[..])),
        );
        for part in 0..4 {
            // At least half of the cells, and sometimes one too few.
            let wanted = [64, 64 + random.below(65), 63, 128][part];
            let mut indices: Vec<u64> = (0..128).collect();
            while indices.len() > wanted {
                indices.remove(random.below(indices.len()));
            }
            let some: Vec<Cell> = indices.iter().map(|&i| cells[i as usize].clone()).collect();
            let result = settings.recover_cells_and_kzg_proofs(&indices, &some);
            let bytes: Vec<Vec<u8>> = some.iter().map(|cell| cell.to_bytes().to_vec()).collect();
            out.case(
                "recover_cells_and_kzg_proofs",
                &[("cell_indices", numbers(&indices)), ("cells", list(&bytes))],
                result.ok().map(|(cells, proofs)| cells_and_proofs(&cells[..], &proofs[..])),
            );
        }
        made.push((commitment, cells, proofs));
    }
    for i in 0..24 {
        let count = [1, 2, 7, 40, 128][i % 5];
        let (mut commitments, mut indices) = (Vec::new(), Vec::new());
        let (mut cells, mut proofs) = (Vec::<Vec<u8>>::new(), Vec::new());
        // Sometimes all cells are of one column.
        let column = random.below(128);
        for _ in 0..count {
            let (commitment, all, all_proofs) = &made[random.below(made.len())];
            let index = if i % 3 == 0 { column } else { random.below(128) };
            commitments.push(*commitment);
            indices.push(index as u64);
            cells.push(all[index].to_bytes().to_vec());
            proofs.push(all_proofs[index].to_bytes());
        }
        if i % 2 == 1 {
            let at = random.below(count);
            match i % 6 {
                1 => spoil(random, &mut cells[at]),
                3 => indices[at] = (indices[at] + 1) % 130,
                _ => proofs[at] = made[1].2[5].to_bytes(),
            }
        }
        let decoded: Vec<Cell> = cells.iter().map(|cell| Cell::from_bytes(cell).unwrap()).collect();
        let result = settings.verify_cell_kzg_proof_batch(&commitments, &indices, &decoded, &proofs);
        let fields = [
            ("commitments", list(&commitments)),
            ("cell_indices", numbers(&indices)),
            ("cells", list(&cells)),
            ("proofs", list(&proofs)),
        ];
        out.case("verify_cell_kzg_proof_batch", &fields, answer(result));
    }
    for (commitment, all, all_proofs) in &made[..2] {
        let index = random.below(128);
        let commitments = [*commitment; 2];
        let indices = [index as u64; 2];
        let two = [all[index].clone(), all[index].clone()];
        let proofs = cancelling(&all_proofs[index].to_bytes());
        let result = settings.verify_cell_kzg_proof_batch(&commitments, &indices, &two, &proofs);
        assert_eq!(result.as_ref().ok(), Some(&false));
        let cells = [all[index].to_bytes().to_vec(), all[index].to_bytes().to_vec()];
        let fields = [
            ("commitments", list(&commitments)),
            ("cell_indices", numbers(&indices)),
            ("cells", list(&cells)),
            ("proofs", list(&proofs)),
        ];
        out.case("verify_cell_kzg_proof_batch", &fields, answer(result));
    }
}

fn main() {
    let folder = env::args().nth(1).expect("usage: oracle FOLDER");
    let settings = ethereum_kzg_settings(0);
    let mut out = Out { folder, count: 0 };
    let mut random = Random(20261221);
    blobs(&mut out, &mut random, settings);
    batches(&mut out, &mut random, settings);
    cells(&mut out, &mut random, settings);
    println!("{} cases, with the answers of c-kzg 2.1.8", out.count);
}
