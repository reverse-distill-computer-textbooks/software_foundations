# QuickChick reference: interfaces and contracts

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/qc-current/QuickChickInterface.html) · [Version 2.1 release](https://softwarefoundations.cis.upenn.edu/qc-current/index.html)

## Select the right tool
Use the official reference to check the exact typeclasses, combinators and flags for a pinned release. Distinguish a generator (inputs), a shrinker (simpler candidate inputs), a printer (diagnostics), and a checker (test outcomes). An executable decision about `P` can bridge a proposition to testing, but reporting syntax and proof syntax differ: the kernel does not accept a random sample as a derivation of P.

## Search, derive, and still inspect
Automatic derivation saves wiring boilerplate, but the derived generator may weight constructors badly or generate mostly shallow terms. Inspect first few samples directly and collect runtime statistics at larger budgets. A generator for a value satisfying an inductive relation should ideally produce witnesses with positive probability for relevant cases; merely avoiding invalid outputs does not establish this.

**Worked example.** A weighted sum of three constructors reaches a rare shape only if its branch is reachable and it has budget to build required children. A shrinker deleting nodes must check that a constructor requiring two children still has two. Such constraints belong in the small test-specific generator or validity decision, not the printer.

**Check yourself.** Does accepting a decidable predicate imply returning a small counterexample? No. Size depends on generation and shrinking; principled checking alone gives no minimization guarantee.

[Run the finite property-checking lab](../labs/qc/README.md)
