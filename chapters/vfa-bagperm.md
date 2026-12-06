# Insertion Sort With Bags

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/BagPerm.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Correctness

The local sorting lemma can state bag preservation without choosing swaps. Use order clauses for arrangement and bag equations for contents.

## Permutations and bags

With an abstract empty bag and addition of singleton occurrences, algebraic equalities expose exactly the invariants a sorting algorithm needs. Different concrete bag representations can honor this interface.

## Main equivalence

Prove permutations induce the same bag by constructor induction, and recover a permutation by picking a matching occurrence and removing it from both multisets. For fewer proof obligations, choose the interface clients actually consume.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
