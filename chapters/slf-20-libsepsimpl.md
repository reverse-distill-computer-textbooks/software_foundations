# Appendix: simplifying entailments

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/LibSepSimpl.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Automate rearrangement, not resource invention

An entailment tactic can normalize associativity/commutativity, simplify empty fragments and match common resource pieces. It cannot make an overlapping split disjoint or prove an unrelated arithmetic invariant without corresponding facts. Examine residual goals for uninstantiated addresses and missing side conditions.

## Worked example

Cancel `a↦3` from both sides of `a↦3 * b↦4 ⊢ b↦4 * a↦3` by exposing matched factors and using a valid structural rule. The superficially similar target `a↦3 * b↦5` leaves a real resource mismatch. No algebraic normalization changes stored values.

## Check yourself

Why inspect the goal after simplification before using search? The remaining obligation may be important, such as an index bound, rather than proof-engine noise.

[Run the local-ownership lab](../labs/slf/README.md)
