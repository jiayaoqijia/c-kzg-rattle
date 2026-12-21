<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">c-kzg-rattle</h1>

<p align="center">
  <strong>KZG commitments for Ethereum's blobs and cells: proved never to panic, and tested to be right</strong>
  <br />
  The functions of <a href="https://github.com/ethereum/c-kzg-4844"><code>c-kzg</code></a>, in the Rust dialect of <a
  href="https://github.com/anthropics/rattle">Rattle</a>, so Cargo builds the same sources, without a proof
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proved-never%20panics%2C%20always%20ends-brightgreen" alt="proved: never panics, always ends" /></a>
  <a href="#what-is-proved"><img src="https://img.shields.io/badge/proved-field%20arithmetic-brightgreen" alt="proved: field arithmetic" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/commitments%20and%20proofs-tested%2C%20not%20proved-yellow" alt="commitments and proofs: tested, not proved" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/secrets-not%20constant%20time-red" alt="secrets: not constant time" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <img src="https://img.shields.io/badge/also%20builds%20with-Cargo-dea584?logo=rust&amp;logoColor=white" alt="also builds with: Cargo" />
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!IMPORTANT]
> **What is proved, and what isn't.** Every function here is proved to have no undefined behaviour, never to panic and
> always to end. The arithmetic of the fields under it is proved to give the right numbers. **That commitments, proofs,
> cells and recovery are right is tested with the official vectors, and not proved.** Nothing runs in constant time, so
> don't use this library with secrets. It is a research project, nobody has audited it, and it isn't ready for
> production.

Rollups put their data on Ethereum in blobs of 128 KiB. A block holds only a commitment of 48 bytes to each, and a node
checks with a short proof that a blob, or one of its 128 cells, belongs to it. From any 64 cells the rest can be
computed. The checks read bytes from strangers, so they must not stop on any of them, and here that is proved. They can
still give a wrong answer, and only tests speak against that.

```rust
use c_kzg::KzgSettings;

let settings = KzgSettings::from_json_text(&trusted_setup, true)?;

let commitment = settings.blob_to_kzg_commitment(&blob)?;
let proof = settings.compute_blob_kzg_proof(&blob, &commitment)?;
assert!(settings.verify_blob_kzg_proof(&blob, &commitment, &proof)?);

let (cells, proofs) = settings.compute_cells_and_kzg_proofs(&blob)?;
let half: Vec<&[u8]> = cells[64..].iter().map(|cell| &cell[..]).collect();
let indices: Vec<u64> = (64..128).collect();
assert!(settings.recover_cells_and_kzg_proofs(&indices, &half)? == (cells, proofs));
```

| Claim | Basis |
|:--|:--|
| No function has undefined behaviour or panics, and each one ends, whatever its input | **Proved** |
| Addition, subtraction, multiplication and conversion in the two fields of the curve give the right numbers, for elements whose limbs are below the prime. That all elements are is [read, not proved](SOUNDNESS.md) | **Proved** |
| Commitments, proofs, checks, cells and recovery are right | **Tested**: 344 official vectors, and 176 cases with the answers of `c-kzg` |
| Checking a blob takes 3.8 ms, where `c-kzg` takes 3.5 ms | **Measured**, on one machine |
| It is safe for secrets | **No claim**. Time and memory accesses depend on the data |
| What Cargo builds is proved | **No claim**. The proofs are about what Bazel builds |

**Related work.** This code comes from [eth-cl-rattle](https://github.com/jiayaoqijia/eth-cl-rattle), a consensus core
for Ethereum. The curve under it is also a library of its own,
[bls12_381-rattle](https://github.com/jiayaoqijia/bls12_381-rattle), of which this repository has a copy.
[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7/curves) has the
check of a proof at one point, as a precompiled contract, also tested and not proved.

## Features

- **Blobs** (EIP-4844): commitments, proofs, and checks one by one or in a batch.
- **Cells** (EIP-7594, PeerDAS): all 128 cells with their proofs, checks of any set of cells of any blobs in one go, and
  recovery from half of the cells.
- **The names of `c-kzg`**, on a `KzgSettings` or on its parts.
- **Proved never to panic** on any input: blobs, cells and lists of a wrong length, numbers above the modulus, points
  outside the group and indices out of order are errors.
- **Two build systems for one source.** The code is in Rattle's Rust dialect, so `cargo build` and `cargo test` work
  with stable Rust as well. What Cargo builds carries no proof.
- **It stands alone.** The curve, SHA-256 and the trusted setup are in this repository.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. With only Rust 1.93 or newer, leave out this step and
every `bazel` command below. The rest works without Rattle, and checks no proofs.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/c-kzg-rattle.git
cd c-kzg-rattle
SETUP=$PWD/c_kzg/trusted_setup_4096.json
bazel build //...
bazel run //example -- $SETUP

# The official test vectors, also those of the curve for Cargo's tests
tests/get_vectors.sh
bazel run //tests/vector_test -- $SETUP $PWD/tests/vectors/crypto/tests/kzg

# More cases, with the answers of the Rust crate c-kzg
cargo run --release --manifest-path tests/oracle/Cargo.toml -- tests/vectors/oracle
bazel run //tests/vector_test -- $SETUP $PWD/tests/vectors/oracle

# The same sources with stable Rust, and without proofs
VECTORS=$PWD/tests/vectors cargo test --release
cargo run --release -p example -- $SETUP
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
repository's own proofs take a few minutes more.

### In your own project

With Bazel, add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "c_kzg_rattle")
local_path_override(module_name = "c_kzg_rattle", path = "../c-kzg-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@c_kzg_rattle//c_kzg",
    ],
)
```

With Cargo, where nothing is proved: `c_kzg = { path = "../c-kzg-rattle/c_kzg" }`.

## Formal verification

`bazel build` checks a proof for every function, and makes no executable if one fails. There are two kinds of claims.

**All code** is under `#![total]`, in the roots that Bazel builds from, such as
[`c_kzg/src/total.rt`](c_kzg/src/total.rt). So each index is shown to be in bounds, each sum, shift and division to be
fine, and each loop to end. These claims say nothing about results.

**The fields of the curve** have contracts, in
[`bls12_381/src/laws.rt`](bls12_381/src/laws.rt). They say which number a sum or a product stands for, modulo the prime.
For the scalars, which are what a blob is made of:

```
fn mul(a: &Fr, b: &Fr) -> Fr
    ensures {
        specs.ReducedScalar a.now →
        specs.ReducedScalar result
            × specs.SameScalar (specs.scalar result) (specs.scalar a.now * specs.scalar b.now)
    };
```

```mermaid
flowchart LR
    src["<b>*.rs</b><br/>plain Rust"] --> rattle["<b>rattle</b><br/>the compiler"]
    laws["<b>bls12_381/src/laws.rt</b><br/>contracts of the fields"] --> rattle
    src -- "the same files" --> cargo["<b>cargo</b><br/>an executable without a proof"]
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>proofs</b><br/>loop invariants and lemmas"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    classDef plain fill:#fff3bf,stroke:#e67700,color:#1b1b1b
    class exe good
    class stop bad
    class cargo plain
```

### What is proved

| Part | Promise |
|:--|:--|
| Everything in `c_kzg`, `bls12_381` and `hashes` | No undefined behaviour, no panic, and it ends, whatever the input |
| The base field, the scalar field and the quadratic extension of the curve | Addition, subtraction, multiplication and conversions give the right numbers |

### What is not proved

Everything else about results: the transforms, the commitments, the proofs, the checks, recovery, and in the curve the
points, the pairing and SHA-256. Nothing connects these to a definition. They rest on [tests](#tests) and on reading.

> [!NOTE]
> "Never panics" isn't "right". Where an index couldn't be shown to be fine, the code gives an error or goes on with a
> zero. That is meant for cases that can't come up, and nothing proves that they can't.

### What the proofs rest on

- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The contracts of the fields**, for what they claim.
- **The whole program.** Rattle gives its guarantee to an executable that it has verified, such as
  [`tests/vector_test`](tests/vector_test), and not to a library by itself.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list, with the known weak spots.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `c_kzg` | 1,140 | 0 | 182 |
| The curve and SHA-256 | 3,762 | 141 | 1,220 |

In `c_kzg`, the proofs are the invariants of loops and what gets smaller in each. The code is written so that a bound
is easy to see. The proofs of the fields are most of the rest.

## Design

A blob is 4,096 numbers: the values of a polynomial at the roots of unity. A cell has 64 values of the same polynomial,
at points that the blob has or doesn't have.

```mermaid
flowchart LR
    blob["blob<br/>4,096 values"] -- "sum of multiples<br/>of the setup" --> c["<b>commitment</b><br/>48 bytes"]
    blob -- "transform back" --> coeff["coefficients"]
    coeff -- "transform, twice" --> cells["<b>128 cells</b><br/>8,192 values"]
    coeff -- "Feist and Khovratovich" --> proofs["<b>128 proofs</b>"]
    cells -- "any 64" --> rec["<b>recovery</b>"]
    rec --> coeff
    c --> check{"<b>one pairing check</b><br/>for many cells or blobs"}
    cells --> check
    proofs --> check
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class rec,coeff step
    class c,cells,proofs done
```

- **Checks** of many blobs or cells add up all equations, each times another power of a hash, and make one check with
  two pairings. Cells of the same column share one interpolation.
- **All proofs of cells at once** come from transforms over points of the curve. `CellProver` keeps the transformed
  setup.
- **Transforms** leave values in bit-reversed order, which is the order of blobs and cells, so nothing is moved.
- **Recovery** multiplies by the polynomial that is zero on the missing cells, and divides it out again at other points.

## API

| Part | Available |
|:--|:--|
| `KzgSettings` | `from_json_text`, and all of the functions below |
| `Setup`, for blobs and checks | `blob_to_kzg_commitment`, `compute_kzg_proof`, `compute_blob_kzg_proof`, `verify_kzg_proof`, `verify_blob_kzg_proof`, `verify_blob_kzg_proof_batch`, `compute_cells`, `verify_cell_kzg_proof_batch` |
| `CellProver`, for the proofs of cells | `compute_cells_and_kzg_proofs`, `recover_cells_and_kzg_proofs` |
| Challenges | `compute_challenge`, `compute_verify_cell_kzg_proof_batch_challenge` |
| `Error` | `Length`, `FieldElement`, `Point`, `Index`, `Setup` |

If you only check proofs, use a `Setup`: a `CellProver` takes a while to prepare, and 1.5 MB.

### Differences from `c-kzg`

- Blobs and cells are slices of bytes, commitments and proofs arrays of 48. There are no types `Blob`, `Cell`,
  `Bytes32` and so on, so a wrong length is an `Error::Length` of the call.
- The setup is read from the JSON text of the consensus specs. There is no `load_trusted_setup_file`, no setup built
  into the library and no `precompute`.
- The errors are different.
- `c-kzg` is C code with bindings for many languages. This is a library for Rattle and Rust only.

## Use it with an AI model

[`skills/c-kzg-rattle`](skills/c-kzg-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function takes, and
what may be claimed. In Claude Code:

```
/plugin marketplace add jiayaoqijia/c-kzg-rattle
/plugin install c-kzg-rattle@c-kzg-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/c-kzg-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a blob from a file, and write its commitment and its 128 cells with their proofs.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`c_kzg/src`](c_kzg/src) | The library in Rust, and `total.rt`, the root for Bazel |
| [`c_kzg/proofs`](c_kzg/proofs) | The invariants of its loops |
| [`c_kzg/trusted_setup_4096.json`](c_kzg/trusted_setup_4096.json) | The trusted setup of Ethereum's mainnet |
| [`bls12_381`](bls12_381) | The curve, copied from [bls12_381-rattle](https://github.com/jiayaoqijia/bls12_381-rattle) |
| [`hashes`](hashes) | SHA-256 |
| [`example`](example) | A small program that is proved never to panic |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/vector_test`](tests/vector_test) | The verified program that reads test vectors, with `json` and `yaml` for the files |
| [`tests/oracle`](tests/oracle) | A Rust program that writes cases with `c-kzg` |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

A verified program replays these, and all pass:

| Cases | From |
|--:|:--|
| 344 | [cryptography-specs](https://github.com/ethereum/cryptography-specs/tree/v0.1.0) v0.1.0, which has the KZG vectors of the consensus specs: twelve functions, with inputs that have to be refused |
| 176 | The Rust crate `c-kzg` 2.1.8: blobs that are random, small, mostly zero or constant, spoiled commitments, numbers, proofs and cells, batches of up to 7 blobs and 128 cells, and recovery from 63 to 128 cells |

For each check that says yes, it also changes the data and wants a no. Cargo runs unit tests, the official vectors and a
round trip on the same sources.

<details>
<summary><b>Twelve planted bugs, and the build refused each of them</b></summary>

Each would make a function panic or run forever:

- a batch of blobs doesn't look at how many proofs there are
- the value at a point reads one number too many
- a blob is read one byte too far
- reading a blob never moves on
- the challenge for cells doesn't look at how many indices there are
- a batch of cells doesn't look at how many cells there are
- recovery doesn't compare the numbers of indices and cells
- recovery compares the first index with one before it
- the transform never halves its step
- the transform back starts with a step of zero
- the setup's reader takes a string that is too short for its first bytes
- the setup's reader doesn't count the digits of a point

</details>

<details>
<summary><b>Thirteen planted bugs that the build accepts, and the vectors catch</b></summary>

These make a result wrong in code that has no contract. The build has nothing to say about them, which shows where the
proofs end. After each, at least one official vector or one case of the Rust crate failed.

- the check of a proof doesn't take off the value
- the challenge leaves out the commitment
- the challenge has the degree in 8 bytes instead of 16
- a proof at a root of unity leaves out the term for that root
- cells are given in natural order
- the second half of the extended blob isn't moved to other points
- the proofs of cells leave out every other row
- recovery doesn't undo its shift
- recovery accepts indices out of order
- recovery accepts one cell too few
- a batch of blobs gives all of them the same weight
- a batch of cells gives all of them the same weight
- a batch of cells doesn't move its interpolation to the place of the cell

The official vectors alone don't notice that a batch gives all blobs the same weight. The cases of the Rust crate were
extended with two wrong proofs that cancel out.

One more bug isn't counted, because no test noticed it: the first check of a cell's index lets twice as many through.

</details>

## Benchmarks

One call on one core, and the lower the better: the shortest of 5 or 10 runs.

| | c-kzg-rattle | `c-kzg` 2.1.8 | `c-kzg`, `precompute` 8 |
|:--|--:|--:|--:|
| `blob_to_kzg_commitment` | 68.2 ms | 70.5 ms | 69.6 ms |
| `compute_blob_kzg_proof` | 68.5 ms | 72.4 ms | 72.8 ms |
| `verify_blob_kzg_proof` | 3.80 ms | 3.51 ms | 3.51 ms |
| `verify_blob_kzg_proof_batch`, 6 blobs | 14.2 ms | 15.3 ms | 15.3 ms |
| `compute_cells` | 3.58 ms | 4.72 ms | 4.73 ms |
| `compute_cells_and_kzg_proofs` | 377 ms | 406 ms | 279 ms |
| `verify_cell_kzg_proof_batch`, 128 cells | 29.0 ms | 27.0 ms | 26.9 ms |
| `recover_cells_and_kzg_proofs`, from 64 cells | 383 ms | 448 ms | 309 ms |

The machine is a virtual one with 32 threads of an Intel Xeon at 2.20 GHz under Linux. Other work was running on it,
with a load of about 23, so the two sides ran in turn, five times each, and the table has the lowest of all. Single
turns were up to about twice as slow. Compare the columns rather than trust the last digits.

Reading the trusted setup, with a check of every point, takes 0.96 s, and preparing the proofs for cells 2.5 s more.
A program does both once. With `precompute`, `c-kzg` keeps larger tables for the proofs of cells, which this library
doesn't have. To run it yourself:

```sh
bazel run //bench -- "$PWD/c_kzg/trusted_setup_4096.json"
cargo run --release --manifest-path bench/rust/Cargo.toml
```

## FAQ

**Is this library verified?** It is proved never to panic, always to end and to have no undefined behaviour, and the
field arithmetic under it is proved to be right. The rest of its results are tested. So don't call the library verified
without saying which of these you mean.

**Is the version that Cargo builds as good?** It is the same code, but rustc compiles it, and nothing is proved about
that. It also hashes with `hashes/src/lanes.rs`, a plain stand-in for the vectors of Rattle's library.

**Do I have to trust the setup?** Yes. Whoever knows its secret can make proofs for anything. It comes from a ceremony
with over 140,000 contributions, and one honest one is enough. The library checks that its points are in their groups,
but not that they are powers of one secret.

**Why does recovery not refuse cells that don't belong together?** It can't tell which are wrong. Check their proofs
with `verify_cell_kzg_proof_batch` first, as [`example`](example/src/blobs.rs) does.

## Security

See [SECURITY.md](SECURITY.md). Nothing here is constant-time, and the library must not be used with secrets. Nobody has
audited it.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License and credits

[GPL-3.0](LICENSE). The code comes from the crates `kzg`, `bls` and `hashes` of
[eth-cl-rattle](https://github.com/jiayaoqijia/eth-cl-rattle/tree/662f654fcafd02ec31337723d4696c64a150d649), at commit
`662f654`:

- **Unchanged** but for the name of the curve's crate: all modules of `c_kzg` that compute something, and their
  invariants. SHA-256 is unchanged.
- **Changed**: the curve, as [bls12_381-rattle](https://github.com/jiayaoqijia/bls12_381-rattle) says: its field
  arithmetic got contracts, and long tags are hashed.
- **New**: `KzgSettings` in `settings.rs`, the example, the comparison with `c-kzg`, and the benchmarks.

The trusted setup comes from the [KZG ceremony](https://github.com/ethereum/kzg-ceremony), as the consensus specs have
it, under [CC0](https://creativecommons.org/publicdomain/zero/1.0/). [THIRD_PARTY.md](THIRD_PARTY.md) says more about
the sources.
