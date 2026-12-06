# QuickChick companion lab: kill the duplicate-dropping mutant

Compare insertion sort against the deterministic list-sorting contract of ordered output and unchanged multiplicities. The example exhausts every list of length 0–4 over three values, 121 cases. It is not random, not the QuickChick plugin, and not a proof of the full sorting contract. The same multiplicity counterexample appears in both portable examples; a separate procedure shrinks another input via deletion only.

```sh
python3 labs/qc/qc.py
python3 labs/qc/qc.py --test
cargo run --quiet --offline --locked --manifest-path labs/qc/Cargo.toml
cargo test --offline --locked --manifest-path labs/qc/Cargo.toml
cd labs/qc && rocq compile FiniteChecks.v
```

The portable demos print:
```text
cases: 121
first mutant failure: 0 0
deletion shrink: 2 2
```

The Rocq standalone file requires the standard library, not the QuickChick plugin. `vm_compute` checks the entire finite corpus and identifies the first mutant failure in size-then-lexicographic order. The separate theorem proves length preservation for arbitrary natural-number lists by induction; it does not prove full sorting correctness. For executable plugin commands and randomized generations, use the [upstream QuickChick Volume 4 setup](https://softwarefoundations.cis.upenn.edu/qc-current/Preface.html).

## Optional check using the real QuickChick library

With QuickChick installed under a matching Rocq toolchain, run `rocq compile PluginCheck.v` from this directory. The file typechecks an explicit generator for three retry outcomes and separately proves the Boolean classifier correct by cases. Verified with Rocq 9.2 and QuickChick 2.2.0. It does **not** execute randomized trials or claim a coverage guarantee; the portable corpus and proofs above do not require QuickChick.
