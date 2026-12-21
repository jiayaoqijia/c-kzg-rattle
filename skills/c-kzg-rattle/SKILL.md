---
name: c-kzg-rattle
description: "Use c-kzg-rattle, KZG commitments to Ethereum's blobs and cells (EIP-4844, EIP-7594, PeerDAS) for Rattle. Use when Rattle or Rust code makes or checks blob commitments and proofs, computes, verifies or recovers cells, or when porting code that uses the `c-kzg` crate. Proved never to panic; only the field arithmetic under it is proved to give right results."
license: GPL-3.0-only
---

# c-kzg-rattle

The functions of the Rust crate `c-kzg`, over bytes: a blob has 131,072 bytes, a cell 2,048, a commitment and a proof
48, and a field element 32.

**What you may claim.** Every function is proved to have no undefined behaviour, never to panic and always to end. The
arithmetic of the curve's fields is proved to give the right numbers. That commitments, proofs, checks and recovery are
right is tested, and not proved. So never write that they are "verified" or "proved correct".

**Don't use it with secrets.** Nothing runs in constant time.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `c-kzg-rattle`. If there is none, clone `https://github.com/jiayaoqijia/c-kzg-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "c_kzg_rattle")
   local_path_override(module_name = "c_kzg_rattle", path = "../c-kzg-rattle")
   ```

3. Add `"@c_kzg_rattle//c_kzg"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

A plain Rust project can depend on the folder `c_kzg` with `path = ".."` and stable Rust. Then nothing is proved.

[`example`](../../example) is a whole program that is proved never to panic. Copy from it, since every build of the
library checks it.

## Call it

The program reads the trusted setup itself, from the text of
[`c_kzg/trusted_setup_4096.json`](../../c_kzg/trusted_setup_4096.json):

```rust
use c_kzg::{CellProver, KzgSettings, Setup};

let setup = Setup::from_json_text(&text, true)?;            // checks each point's group
let settings = KzgSettings::from_json_text(&text, true)?;   // the same, and ready to make proofs of cells

let commitment = settings.blob_to_kzg_commitment(&blob)?;                      // [u8; 48]
let proof = settings.compute_blob_kzg_proof(&blob, &commitment)?;
let valid = settings.verify_blob_kzg_proof(&blob, &commitment, &proof)?;       // Ok(false) if wrong
let (cells, proofs) = settings.compute_cells_and_kzg_proofs(&blob)?;           // 128 of each
let fine = settings.verify_cell_kzg_proof_batch(&commitments, &indices, &cells, &proofs)?;
let (all, all_proofs) = settings.recover_cells_and_kzg_proofs(&indices, &cells)?;
```

- **Make one, and keep it.** Preparing a `KzgSettings` takes far longer than a call. For checks alone use a `Setup`.
- **An ill-formed input is an `Err`, and a wrong proof is `Ok(false)`.** Handle both, and don't treat an `Err` as valid.
- **Lists run side by side.** `verify_cell_kzg_proof_batch` takes a commitment for each cell, also if many cells have
  the same one.
- **Field elements** are big-endian and below the modulus, so not all bytes make a blob. Data that keeps the top byte
  of each 32 at zero always does.
- **Before `recover_cells_and_kzg_proofs`**, check the proofs of the cells. It doesn't notice cells of different blobs.
  It needs at least 64 cells with ascending indices.
- **Slices of slices**: `cells` is a `&[&[u8]]`, so make a `Vec<&[u8]>` from a `Vec<Vec<u8>>`.
- **From `c-kzg`**: there are no `Blob`, `Cell` and `Bytes48`, no `load_trusted_setup_file` and no `precompute`.

## Prove with it

Calls add no goals to your proof, since the library is `#![total]`. To show that your own program never panics, put
`#![never_panics]` in its root, as [`example/src/never_panics.rt`](../../example/src/never_panics.rt) does, and note
that `println!` may panic, where `write_all` doesn't. No function here has a contract about its result. Those of the
scalar field are in [`bls12_381/src/laws.rt`](../../bls12_381/src/laws.rt).

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- Don't weaken a contract, and don't use `unproved`, `proved = False` or an axiom, because then the proof says nothing.
- Test against known commitments and proofs too, since the proofs don't cover the results.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
