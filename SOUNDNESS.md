# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

What you would like to know is: *this library checks blobs and cells rightly.* What is proved is less: *no call has
undefined behaviour or panics, each one ends, and the arithmetic of the fields below it is right.*

## What is proved

**No function in `c_kzg`, `bls12_381` and `hashes` panics, and each one ends, whatever its input.** That is `#![total]`
in their files `src/total.rt`, the roots that Bazel builds from. These only list the modules, which are the same ones
that Cargo builds. The two crates that read the test files, `tests/json` and `tests/yaml`, have it too.

**The base field, the scalar field and the quadratic extension of the curve compute the right numbers**, as far as
[`bls12_381/src/laws.rt`](bls12_381/src/laws.rt) says: addition, subtraction, multiplication, squaring in the extension,
and the conversions between numbers and limbs. [`bls12_381/specs/Lib.antt`](bls12_381/specs/Lib.antt) defines which
number the limbs stand for.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. The example is also proved never to panic, by
[`#![never_panics]`](example/src/never_panics.rt). The other two may panic.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- There is no `unsafe` block here, no foreign code, no `proved = False`, no `unproved` module and no axiom. This prints
  nothing:

  ```bash
  grep -rnE "proved|axioms|cc_deps" --include=BUILD.bazel c_kzg bls12_381 hashes example tests bench
  grep -rnE "unsafe|extern" --include='*.r[st]' --exclude-dir=oracle c_kzg bls12_381 hashes example tests bench
  ```

  The programs that call `c-kzg`, in `tests/oracle` and `bench/rust`, run C code. Cargo builds those, and no proof is
  about them.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the results right: commitments, proofs, checks, cells, recovery, and points and pairings below them? | [Tests](README.md#tests): 344 official vectors, and 176 cases with the answers of `c-kzg` |
| Are the limbs always below the prime, as the contracts of the fields ask? | By reading. A type doesn't hold it as an invariant |
| Does the time depend on the data? | Yes. Don't use this library with secrets |
| Does it end in good time? | It is proved to end, but not how soon |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |
| What does Cargo build? | Nothing is proved about that. Those programs rely on `rustc`. They also hash with `hashes/src/lanes.rs` in place of the vectors of Rattle's library, so Cargo's tests say nothing about those |

**"Never panics" isn't "right".** Where a sum, an index or a division couldn't be shown to be fine, the code gives an
error, or goes on with a limit or a zero. That is meant for cases that can't come up, but nothing proves that they
can't.

## Known weak spots

- **The trusted setup is trusted.** It is read from a file. The points are checked to be on their curves, and in their
  groups if `is_strict` holds, and the first ones to be the generators. Nothing checks that they are the powers of one
  secret. Whoever knows that secret can make a proof for anything.
- **Batches.** `verify_blob_kzg_proof_batch` and `verify_cell_kzg_proof_batch` check one combination of all equations,
  with powers of a hash of the whole batch, as the consensus specs say. Someone who can find a batch that cancels out
  gets a wrong proof through. If a batch is wrong, nothing says which part of it was.
- **Recovery doesn't check that the cells belong together.** For cells of different blobs it gives cells of no blob, and
  no error. Check their proofs first.
- **`compute_blob_kzg_proof` doesn't compare the commitment with the blob's own**, so a wrong one gives a wrong proof.
  That is as in the specs.

## What the proofs rest on

- **The contracts of the fields**, for what they claim. A proof shows that the code does what they say, not that they
  say what you want.
- **AnTT**, which checks the proofs. It is new, and nobody has read all of it.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was verified, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
