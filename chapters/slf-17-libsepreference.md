# Appendix: the full construction

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/LibSepReference.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Follow definitions, laws, and proof interfaces

A working separation logic library layers heap algebra and assertions, a concrete semantics, triples, rule derivations, and tactics. Trace which layer each lemma depends on. Avoid proving a tactic convenient by assuming a stronger semantic rule than the book establishes.

## Worked example

The lab models heaps by observations `address → option value`, defines a left-biased union, and restricts admissible use to disjoint fragments. Its central equality is pointwise. The full construction needs more than that equation: operational semantics, result-sensitive postconditions and derived rules for a richer language.

## Check yourself

Is a pointwise agreement theorem about two implementations a kernel theorem about their source programs? Only if those source programs were the terms formalized and related. The lab's Rocq theorem does not certify the Python or Rust files.

[Run the local-ownership lab](../labs/slf/README.md)
