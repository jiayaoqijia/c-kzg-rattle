// Copyright 2026 The bls12_381-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Names of the Rust crate `bls12_381`, for what is here under another one.

use crate::curve::Affine;
use crate::fp::Fp;
use crate::fp2::Fp2;
use crate::fp12::Fp12;
use crate::fr::Fr;
use crate::g1::{G1, G1Affine};
use crate::g2::{G2, G2Affine};
use crate::pairing::{PreparedG2, pairing_product};

pub type Scalar = Fr;
/// In Jacobian coordinates, where the Rust crate has homogeneous ones.
pub type G1Projective = G1;
/// In Jacobian coordinates, where the Rust crate has homogeneous ones.
pub type G2Projective = G2;
pub type G2Prepared = PreparedG2;
/// A result of `pairing`. Its operation is `mul`, where the Rust crate writes `+`.
pub type Gt = Fp12;

/// The pairing of two points, which have to be in their subgroups.
///
/// As in most libraries, this is the cube of the pairing that the definition
/// gives. That is a pairing too.
pub fn pairing(p: &G1Affine, q: &G2Affine) -> Gt {
    let prepared = PreparedG2::new(q);
    pairing_product(&[(*p, &prepared)])
}

impl Affine<Fp> {
    /// The same as `to_bytes`.
    pub fn to_compressed(&self) -> [u8; 48] {
        self.to_bytes()
    }

    /// The same as `from_bytes`.
    pub fn from_compressed(bytes: &[u8; 48]) -> Option<G1Affine> {
        G1Affine::from_bytes(bytes)
    }
}

impl Affine<Fp2> {
    /// The same as `to_bytes`.
    pub fn to_compressed(&self) -> [u8; 96] {
        self.to_bytes()
    }

    /// The same as `from_bytes`.
    pub fn from_compressed(bytes: &[u8; 96]) -> Option<G2Affine> {
        G2Affine::from_bytes(bytes)
    }
}
