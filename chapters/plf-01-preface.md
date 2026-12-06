# Preface

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/Preface.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## State what a proof covers

Program verification gives a mathematical account of a particular program under a specification. Type systems instead enforce broad, syntactic restrictions on a class of programs; the theorem connects those restrictions to execution. Both use a precise operational model, so the model, not the theorem prover alone, determines which real-world behaviors the proof addresses. Learn the distinction between a proposition about all terms and a finite test harness that finds mistakes in examples.

**Worked case.** For a source expression and its optimized form, verify that evaluation produces the same result on every input. Separately, prove that well-typed source programs never encounter a bad operand. Neither claim says the program meets a deadline, which would need a cost model.

**Check yourself.** Why can two independently written tests agree on a wrong output? They may share a bug or underspecified oracle. State an independent invariant and prove it for all inputs rather than treating cross-language agreement as a theorem.

[Run the companion lab](../labs/plf/README.md)
