# Core QuickChick: generation and shrinking

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/qc-current/QC.html) · [Version 2.1 release](https://softwarefoundations.cis.upenn.edu/qc-current/index.html)

## Generators and budgets
A generator describes random choices, often parameterized by a size budget. Binding a random length and then drawing elements differs from drawing two independently sized recursive branches: recover both termination and a useful size distribution. For trees and recursive syntax, include a base case at size zero and decrease or divide the budget when recursing. Use custom generators when the natural random shape would rarely exercise a target behavior.

## Checkers, discards, and coverage
A checker determines success, failure, or a discarded case. For implications, rejected preconditions are not passing cases; report accepted and discarded counts. With a duplicate-heavy distribution, one can test a sorting bug directly rather than discarding almost all inputs from an enormous alphabet. Collect histograms for lists by size and number of repeated values; a flat pass counter misses holes. A successful test is bounded evidence from that experiment, not a theorem.

## Shrinking and mutation
Shrink using a simpler candidate only when the same property still fails. With a precondition, candidates should preserve it or be rejected before checking. Deletion-only shrinking terminates because length decreases. It finds a local minimum for that candidate order, not necessarily the globally smallest witness.

**Worked example.** Compare insertion sort with an intentionally deduplicating mutant. Exhaustively enumerate lists up to length 4 over `{0,1,2}` for 121 total cases. The first counterexample to multiplicity preservation is `[0,0]` when enumeration is ordered first by length and then lexicographically. The finite lab also shrinks `[2,1,2,0]` to `[2,2]`.

**Check yourself.** Why can expanding the element range make this bug harder to discover? Independent draws collide less frequently; a larger domain can lower coverage of repetition.

[Run the finite property-checking lab](../labs/qc/README.md)
