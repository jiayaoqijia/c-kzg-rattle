# Contributing

Issues and pull requests are welcome. For a large change, please open an issue first.

For a security problem, see [SECURITY.md](SECURITY.md) instead.

## Setting up

The build and the proofs need Rattle on x86-64 Linux. The [quickstart](README.md#quickstart) says how to get it. The
tests for Cargo, and the comparison with `c-kzg`, need Rust 1.93 or newer.

## What a change needs

1. `bazel build //...` ends with exit status 0. It checks every proof, and nothing else gives a verdict.
   `bazel run //c_kzg:c_kzg.dev` is faster, and lists the goals that are still open.
2. The [quickstart](README.md#quickstart)'s commands pass: the official vectors, the comparison, and `cargo test`.
3. There are no axioms, no `unproved`, no `proved = False`, no `unsafe`, and no contract that promises less than before.
   `#![total]` stays in the roots.
4. New behaviour comes with a test. A new contract, for what is only tested so far, is very welcome.

The [skill](skills/c-kzg-rattle/SKILL.md) in this repository and [Rattle's
own](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills) help if you work with
an AI model.

There is no CI, because checking the proofs needs a large machine. Please say in the pull request which commands you
ran. If you can't run the build, say so, and a maintainer will.

## Code

- The library's `.rs` files are plain Rust that both `cargo` and `bazel` build. Each new module goes into
  `src/lib.rs` and into `src/total.rt`.
- `bls12_381` and `hashes` are copies from [bls12_381-rattle](https://github.com/jiayaoqijia/bls12_381-rattle). Change
  them there first, and copy them whole.
- Keep the names of `c-kzg`, and the bytes of the consensus specs.
- No dependencies, and no `unsafe`.

## Commits and pull requests

- Start a commit's subject with the part that it changes, such as `cells: share the inversions`.
- One change per pull request. A bug fix comes with a test that fails without it.

## License

Your contribution will be under the [GNU General Public License, version 3](LICENSE), like the rest. Start each new
source file with the two lines that the newer files have. If you take code from elsewhere, say so in the file, and add
its source to [THIRD_PARTY.md](THIRD_PARTY.md).
