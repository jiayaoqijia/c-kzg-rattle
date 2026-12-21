// Copyright 2026 The bls12_381-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The traits of `laws.rt` without their contracts, for Cargo. Stable rustc can't
// read a contract, and what it builds carries no proof.

use crate::fp::Fp;
use crate::fp2::Fp2;
use crate::fr::Fr;

/// Rows of a long multiplication.
pub trait Rows {
    /// The low and the high half of `a * b`.
    fn wide(a: u64, b: u64) -> (u64, u64);

    /// `t + a * w`: the lowest limb, and the six above it.
    fn add_row6(t: &[u64; 6], a: &[u64; 6], w: u64) -> (u64, [u64; 6]);

    /// `t + a * w`: the lowest limb, and the four above it.
    fn add_row4(t: &[u64; 4], a: &[u64; 4], w: u64) -> (u64, [u64; 4]);
}

/// The limbs of the base field.
pub trait FpLimbs {
    /// The sum, without its last carry.
    fn raw_add(a: &[u64; 6], b: &[u64; 6]) -> [u64; 6];

    /// The difference, and whether it is below zero.
    fn raw_sub(a: &[u64; 6], b: &[u64; 6]) -> ([u64; 6], bool);

    /// One of two numbers.
    fn pick(first: bool, a: &[u64; 6], b: &[u64; 6]) -> [u64; 6];

    /// Takes `P` off a number below `2 P`, if that leaves at least zero.
    fn reduce(t: &[u64; 6]) -> [u64; 6];

    /// The sum modulo `P`.
    fn add(a: &[u64; 6], b: &[u64; 6]) -> [u64; 6];

    /// The difference modulo `P`.
    fn sub(a: &[u64; 6], b: &[u64; 6]) -> [u64; 6];

    /// The sum of `a[k] * b[k]`, by Montgomery's multiplication.
    fn sum_of_products<const N: usize>(a: [&Fp; N], b: [&Fp; N]) -> [u64; 6];
}

/// The base field, as numbers modulo `p`.
pub trait FpLaws {
    fn add(a: &Fp, b: &Fp) -> Fp;

    fn sub(a: &Fp, b: &Fp) -> Fp;

    /// Right for any limbs of `b`, reduced or not.
    fn mul(a: &Fp, b: &Fp) -> Fp;

    /// The element for a number of 384 bits.
    fn from_limbs(limbs: &[u64; 6]) -> Fp;

    /// The number that an element stands for.
    fn to_limbs(a: &Fp) -> [u64; 6];

    /// The sum with no reduction.
    fn loose_add(a: &Fp, b: &Fp) -> Fp;

    /// `p - a`, which is `p` itself for zero.
    fn loose_neg(a: &Fp) -> Fp;
}

/// The limbs of a scalar.
pub trait FrLimbs {
    /// The sum, without its last carry.
    fn raw_add(a: &[u64; 4], b: &[u64; 4]) -> [u64; 4];

    /// The difference, and whether it is below zero.
    fn raw_sub(a: &[u64; 4], b: &[u64; 4]) -> ([u64; 4], bool);

    /// One of two numbers.
    fn pick(first: bool, a: &[u64; 4], b: &[u64; 4]) -> [u64; 4];

    /// Takes `ORDER` off a number below twice that, if that leaves at least zero.
    fn reduce(t: &[u64; 4]) -> [u64; 4];

    /// The sum modulo `ORDER`.
    fn add(a: &[u64; 4], b: &[u64; 4]) -> [u64; 4];

    /// The difference modulo `ORDER`.
    fn sub(a: &[u64; 4], b: &[u64; 4]) -> [u64; 4];

    /// Montgomery's multiplication.
    fn mul(a: &[u64; 4], b: &[u64; 4]) -> [u64; 4];
}

/// The scalar field, as numbers modulo `q`.
pub trait FrLaws {
    fn add(a: &Fr, b: &Fr) -> Fr;

    fn sub(a: &Fr, b: &Fr) -> Fr;

    /// Right for any limbs of `b`, reduced or not.
    fn mul(a: &Fr, b: &Fr) -> Fr;

    /// The element for a number of 256 bits.
    fn from_limbs(limbs: &[u64; 4]) -> Fr;

    /// The number that an element stands for.
    fn to_limbs(a: &Fr) -> [u64; 4];
}

/// The quadratic extension: `c0 + c1 u`, where `u * u` is minus one.
pub trait Fp2Laws {
    fn add(a: &Fp2, b: &Fp2) -> Fp2;

    fn sub(a: &Fp2, b: &Fp2) -> Fp2;

    fn mul(a: &Fp2, b: &Fp2) -> Fp2;

    fn square(a: &Fp2) -> Fp2;
}
