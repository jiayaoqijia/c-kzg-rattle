// Copyright 2026 The c-kzg-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// All functions in one place, as the Rust crate `c-kzg` has them.

use crate::{CellProver, Error, Setup};

/// The trusted setup, prepared for everything: the `Setup` and the `CellProver` that is
/// made from it. The methods have the names of `c_kzg::KzgSettings`, but blobs, cells,
/// commitments and proofs are plain bytes.
///
/// Without proofs for cells, a `Setup` alone is enough, and much faster to make.
pub struct KzgSettings {
    setup: Setup,
    prover: CellProver,
}

impl KzgSettings {
    /// Reads the JSON file of the consensus specs, like `Setup::from_json_text`.
    pub fn from_json_text(text: &str, is_strict: bool) -> Result<KzgSettings, Error> {
        let setup = Setup::from_json_text(text, is_strict)?;
        let prover = CellProver::new(&setup);
        Ok(KzgSettings { setup, prover })
    }

    pub fn setup(&self) -> &Setup {
        &self.setup
    }

    pub fn blob_to_kzg_commitment(&self, blob: &[u8]) -> Result<[u8; 48], Error> {
        self.setup.blob_to_kzg_commitment(blob)
    }

    /// A proof of the blob's value at z, and the value.
    pub fn compute_kzg_proof(
        &self,
        blob: &[u8],
        z: &[u8; 32],
    ) -> Result<([u8; 48], [u8; 32]), Error> {
        self.setup.compute_kzg_proof(blob, z)
    }

    pub fn compute_blob_kzg_proof(
        &self,
        blob: &[u8],
        commitment: &[u8; 48],
    ) -> Result<[u8; 48], Error> {
        self.setup.compute_blob_kzg_proof(blob, commitment)
    }

    pub fn verify_kzg_proof(
        &self,
        commitment: &[u8; 48],
        z: &[u8; 32],
        y: &[u8; 32],
        proof: &[u8; 48],
    ) -> Result<bool, Error> {
        self.setup.verify_kzg_proof(commitment, z, y, proof)
    }

    pub fn verify_blob_kzg_proof(
        &self,
        blob: &[u8],
        commitment: &[u8; 48],
        proof: &[u8; 48],
    ) -> Result<bool, Error> {
        self.setup.verify_blob_kzg_proof(blob, commitment, proof)
    }

    pub fn verify_blob_kzg_proof_batch(
        &self,
        blobs: &[&[u8]],
        commitments: &[[u8; 48]],
        proofs: &[[u8; 48]],
    ) -> Result<bool, Error> {
        self.setup
            .verify_blob_kzg_proof_batch(blobs, commitments, proofs)
    }

    pub fn compute_cells(&self, blob: &[u8]) -> Result<Vec<Vec<u8>>, Error> {
        self.setup.compute_cells(blob)
    }

    /// The cells of a blob and their proofs.
    #[allow(clippy::type_complexity)]
    pub fn compute_cells_and_kzg_proofs(
        &self,
        blob: &[u8],
    ) -> Result<(Vec<Vec<u8>>, Vec<[u8; 48]>), Error> {
        self.prover.compute_cells_and_kzg_proofs(&self.setup, blob)
    }

    /// All cells and their proofs, from at least half of the cells. The indices have to be
    /// in ascending order. Nothing checks that the given cells belong together.
    #[allow(clippy::type_complexity)]
    pub fn recover_cells_and_kzg_proofs(
        &self,
        cell_indices: &[u64],
        cells: &[&[u8]],
    ) -> Result<(Vec<Vec<u8>>, Vec<[u8; 48]>), Error> {
        self.prover
            .recover_cells_and_kzg_proofs(&self.setup, cell_indices, cells)
    }

    pub fn verify_cell_kzg_proof_batch(
        &self,
        commitments: &[[u8; 48]],
        cell_indices: &[u64],
        cells: &[&[u8]],
        proofs: &[[u8; 48]],
    ) -> Result<bool, Error> {
        self.setup
            .verify_cell_kzg_proof_batch(commitments, cell_indices, cells, proofs)
    }
}
