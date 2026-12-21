# Security

**Don't use this in production.** It is a research project, nobody has audited it, and only the newest commit on `main`
gets fixes. Nothing here runs in constant time, so don't use it with secrets, and never use the curve below it with real
secret keys.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/c-kzg-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- A wrong proof that is accepted, or a right one that is refused.
- Any other wrong result. Most results are tested and not proved, so this can happen.
- A panic or an endless loop in the library, or undefined behaviour in a program that Rattle has verified.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report: timing depends on the data, the proofs say nothing about time and memory use,
and the points in [SOUNDNESS.md](SOUNDNESS.md#known-weak-spots).

A bug in the curve belongs to [bls12_381-rattle](https://github.com/jiayaoqijia/bls12_381-rattle), and one in the
compiler, the proof checker or the standard library to [Rattle](https://github.com/anthropics/rattle).
