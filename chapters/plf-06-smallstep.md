# Small-step Operational Semantics

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/Smallstep.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Distinguish a value from getting stuck

Big-step evaluates a whole program or expression to a result and is concise for terminating runs. A small-step relation gives one transition and reveals order, stuck intermediate states, and interleaving. Its reflexive-transitive closure admits zero steps. Determinism means at most one next term, not that a next term always exists. A normal form has no step; to equate normal forms and values requires a progress-style lemma.

**Worked case.** In a left-to-right evaluator, step `(1+2)+(3+4)` to `3+(3+4)`, then to `3+7`, then to `10`. `true+1` has neither a numerical result nor a valid arithmetic step. The lab reports a distinct stuck result; it never calls that case a value. For shared-state concurrent commands, replace uniqueness of the next step by a scheduling relation and reason about all relevant schedules.

**Check yourself.** Does a language without a big-step derivation for `e` distinguish an infinite run from the absence of a typing rule for an operand? Not by absence alone. Inspect small steps and whether a nonvalue becomes normal.

[Run the companion lab](../labs/plf/README.md)
