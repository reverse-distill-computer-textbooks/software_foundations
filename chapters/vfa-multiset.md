# Insertion Sort Verified With Multisets

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/Multiset.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Multisets

Use a count per key; equality is pointwise count equality. The multiset of a list does not remember order.

## Sort specification

Require sortedness plus equal counts. For inputs [2,2,5] and output [2,5], a set comparison misses the dropped duplicate but a multiset exposes it.

## Verification

Split insertion on the comparison and show that its resulting count function increases exactly once at the inserted key. Compose this property over the input recursion.

## Equivalence with permutation

Every permutation constructor preserves counts. Conversely remove one matching occurrence at a time, justify existence by a positive count, and use list permutation to move it to the front. This bridge lets either specification support the same top-level claim.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
