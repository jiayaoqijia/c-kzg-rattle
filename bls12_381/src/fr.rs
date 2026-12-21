// The scalar field of BLS12-381: numbers modulo the order of the groups, a
// prime of 255 bits.

use crate::constants::{ORDER, ORDER_INVERSE, ORDER_MINUS_TWO, ORDER_RADIX, ORDER_RADIX_SQUARED};
use crate::field::{Field, Ring};
use crate::laws::{FrLaws, FrLimbs, Rows};
use crate::limbs::{Limbs, is_at_least, read_limb, write_limb};

/// An element `a`, as the limbs of `a * 2^256` modulo `ORDER`. They are
/// always below `ORDER`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fr(pub [u64; 4]);

impl FrLimbs for Fr {
    #[inline(always)]
    fn raw_add(a: &[u64; 4], b: &[u64; 4]) -> [u64; 4] {
        let (s0, c) = a[0].carrying_add(b[0], false);
        let (s1, c) = a[1].carrying_add(b[1], c);
        let (s2, c) = a[2].carrying_add(b[2], c);
        let (s3, _) = a[3].carrying_add(b[3], c);
        [s0, s1, s2, s3]
    }

    #[inline(always)]
    fn raw_sub(a: &[u64; 4], b: &[u64; 4]) -> ([u64; 4], bool) {
        let (d0, c) = a[0].borrowing_sub(b[0], false);
        let (d1, c) = a[1].borrowing_sub(b[1], c);
        let (d2, c) = a[2].borrowing_sub(b[2], c);
        let (d3, c) = a[3].borrowing_sub(b[3], c);
        ([d0, d1, d2, d3], c)
    }

    #[inline(always)]
    fn pick(first: bool, a: &[u64; 4], b: &[u64; 4]) -> [u64; 4] {
        [
            if first { a[0] } else { b[0] },
            if first { a[1] } else { b[1] },
            if first { a[2] } else { b[2] },
            if first { a[3] } else { b[3] },
        ]
    }

    #[inline(always)]
    fn reduce(t: &[u64; 4]) -> [u64; 4] {
        let (less, below) = Fr::raw_sub(t, &ORDER);
        Fr::pick(below, t, &less)
    }

    #[inline(always)]
    fn add(a: &[u64; 4], b: &[u64; 4]) -> [u64; 4] {
        Fr::reduce(&Fr::raw_add(a, b))
    }

    #[inline(always)]
    fn sub(a: &[u64; 4], b: &[u64; 4]) -> [u64; 4] {
        let (difference, below) = Fr::raw_sub(a, b);
        Fr::pick(below, &Fr::raw_add(&difference, &ORDER), &difference)
    }

    // One limb of `b` at a time.
    #[inline(always)]
    fn mul(a: &[u64; 4], b: &[u64; 4]) -> [u64; 4] {
        let mut t = [0u64; 4];
        let mut i = 0;
        while i < 4 {
            let (low, rest) = Limbs::add_row4(&t, a, b[i]);
            let scale = low.wrapping_mul(ORDER_INVERSE);
            t = Limbs::add_row4(&[low, rest[0], rest[1], rest[2]], &ORDER, scale).1;
            // The sum stays below `2 * ORDER`, which fits.
            t[3] = t[3].wrapping_add(rest[3]);
            i += 1;
        }
        Fr::reduce(&t)
    }
}

impl FrLaws for Fr {
    #[inline(always)]
    fn add(a: &Fr, b: &Fr) -> Fr {
        Fr(<Fr as FrLimbs>::add(&a.0, &b.0))
    }

    #[inline(always)]
    fn sub(a: &Fr, b: &Fr) -> Fr {
        Fr(<Fr as FrLimbs>::sub(&a.0, &b.0))
    }

    #[inline(always)]
    fn mul(a: &Fr, b: &Fr) -> Fr {
        Fr(<Fr as FrLimbs>::mul(&a.0, &b.0))
    }

    // A product is right for any second factor of 256 bits.
    #[inline(always)]
    fn from_limbs(limbs: &[u64; 4]) -> Fr {
        Fr(<Fr as FrLimbs>::mul(&ORDER_RADIX_SQUARED, limbs))
    }

    #[inline(always)]
    fn to_limbs(a: &Fr) -> [u64; 4] {
        <Fr as FrLimbs>::mul(&a.0, &[1, 0, 0, 0])
    }
}

impl Fr {
    pub const ZERO: Fr = Fr([0; 4]);
    pub const ONE: Fr = Fr(ORDER_RADIX);

    pub fn from_u64(value: u64) -> Fr {
        Fr::from_number(&[value, 0, 0, 0])
    }

    /// The element for any number of 256 bits, modulo `ORDER`.
    pub fn from_number(limbs: &[u64; 4]) -> Fr {
        <Fr as FrLaws>::from_limbs(limbs)
    }

    /// The number that this stands for.
    pub fn number(&self) -> [u64; 4] {
        <Fr as FrLaws>::to_limbs(self)
    }

    /// Reads a big-endian number below `ORDER`.
    pub fn from_bytes(bytes: &[u8; 32]) -> Option<Fr> {
        Fr::from_slice(bytes)
    }

    /// Reads a big-endian number below `ORDER` from 32 bytes. Any other
    /// length gives `None`.
    pub fn from_slice(bytes: &[u8]) -> Option<Fr> {
        if bytes.len() != 32 {
            return None;
        }
        let limbs = [
            read_limb(bytes, 0),
            read_limb(bytes, 1),
            read_limb(bytes, 2),
            read_limb(bytes, 3),
        ];
        if is_at_least(&limbs, &ORDER) {
            None
        } else {
            Some(Fr::from_number(&limbs))
        }
    }

    /// Reads a big-endian number modulo `ORDER`, such as a hash.
    pub fn from_hash(bytes: &[u8; 32]) -> Fr {
        Fr::from_number(&[
            read_limb(bytes, 0),
            read_limb(bytes, 1),
            read_limb(bytes, 2),
            read_limb(bytes, 3),
        ])
    }

    pub fn to_bytes(&self) -> [u8; 32] {
        let limbs = self.number();
        let mut out = [0u8; 32];
        let mut i = 0;
        while i < 4 {
            write_limb(&mut out, i, limbs[i]);
            i += 1;
        }
        out
    }
}

impl Ring for Fr {
    fn zero() -> Fr {
        Fr::ZERO
    }

    fn one() -> Fr {
        Fr::ONE
    }

    fn add(&self, other: &Fr) -> Fr {
        <Fr as FrLaws>::add(self, other)
    }

    fn sub(&self, other: &Fr) -> Fr {
        <Fr as FrLaws>::sub(self, other)
    }

    fn neg(&self) -> Fr {
        Fr::ZERO.sub(self)
    }

    fn mul(&self, other: &Fr) -> Fr {
        <Fr as FrLaws>::mul(self, other)
    }

    fn square(&self) -> Fr {
        self.mul(self)
    }

    fn mul_sub(&self, a: &Fr, b: &Fr, c: &Fr) -> Fr {
        self.mul(a).sub(&b.mul(c))
    }
}

impl Field for Fr {
    fn invert(&self) -> Fr {
        self.pow(&ORDER_MINUS_TWO)
    }
}
