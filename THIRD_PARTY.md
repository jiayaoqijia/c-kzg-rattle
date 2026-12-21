# Third-party sources

Everything here is under the [GNU General Public License, version 3](LICENSE), except the trusted setup. This page
lists what comes from elsewhere.

## The trusted setup

`c_kzg/trusted_setup_4096.json` comes from the [KZG ceremony](https://github.com/ethereum/kzg-ceremony), unchanged from
the [consensus specs](https://github.com/ethereum/consensus-specs/tree/v1.7.0) v1.7.0, where it is
`presets/mainnet/trusted_setups/trusted_setup_4096.json`. It is under
[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/): its authors have waived their rights to it.

## eth-cl-rattle

The code comes from
[eth-cl-rattle](https://github.com/jiayaoqijia/eth-cl-rattle/tree/662f654fcafd02ec31337723d4696c64a150d649) at commit
`662f654`, by the same author and under the same license.

| Here | There | |
|:--|:--|:--|
| `c_kzg/src/`: `blob.rs`, `cells.rs`, `fft.rs`, `proofs.rs`, `recovery.rs`, `setup.rs`, `tests.rs`, and `c_kzg/proofs`, `c_kzg/tests` | `crates/kzg` | Unchanged but for the names of the crates |
| `c_kzg/src/lib.rs`, `total.rt` | `crates/kzg/src` | Changed for the new module and constants |
| `bls12_381/` | `crates/bls` | By way of [bls12_381-rattle](https://github.com/jiayaoqijia/bls12_381-rattle), whose `THIRD_PARTY.md` lists each file. The arithmetic of the fields moved into `impl`s of traits with contracts, and tags of more than 255 bytes are hashed. The contracts, the specification and the proofs about the fields are new |
| `hashes/` | `crates/hashes` | SHA-256 only, whose code is unchanged. Keccak was left out |
| `tests/json`, `tests/yaml`, `tests/vector_test` | `crates/json`, `crates/yaml`, `tests/conformance` | The readers are unchanged. The program has only the part for blobs and cells |

New are `c_kzg/src/settings.rs`, `example`, `bench`, `tests/oracle`, `tests/get_vectors.sh`, the skill and the
documents.

## Specifications

| What | From | License |
|:--|:--|:--|
| Commitments, proofs and cells | The [consensus specs](https://github.com/ethereum/consensus-specs/tree/v1.7.0) v1.7.0 and the [cryptography specs](https://github.com/ethereum/cryptography-specs) | CC0 |
| The map to the curve's second group and its isogeny, in `bls12_381` | [RFC 9380](https://www.rfc-editor.org/rfc/rfc9380), sections 8.8 and E.3 | The [IETF Trust's terms](https://trustee.ietf.org/license-info/) |

All proofs of cells at once follow Feist and Khovratovich, "Fast amortized KZG proofs". No code comes from there.

## Not in this repository

- **Test vectors.** `tests/get_vectors.sh` downloads those of the [cryptography
  specs](https://github.com/ethereum/cryptography-specs), which are CC0, and for the curve those of
  [bls12-381-tests](https://github.com/ethereum/bls12-381-tests). They keep their own licenses.
- **The Rust crate** [`c-kzg`](https://github.com/ethereum/c-kzg-4844) (Apache-2.0). `tests/oracle` and `bench/rust`
  depend on it, and `cargo` downloads it. The names of the functions, of `KzgSettings` and of the constants are those of
  that crate. No code comes from it. `tests/oracle` also depends on
  [`bls12_381`](https://github.com/zkcrypto/bls12_381) (MIT or Apache-2.0), to spoil proofs.
- **[Rattle](https://github.com/anthropics/rattle)** and its standard library, under the Apache License 2.0. A program
  that you build contains parts of them.

The random numbers in `tests/oracle/src/main.rs` come from SplitMix64, by Sebastiano Vigna, which is in the public
domain.
