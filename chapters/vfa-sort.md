# Insertion Sort

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/Sort.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Program

Recursively sort the tail, then insert the head at its first legal position. The termination argument follows recursive descent through the tail.

## Specification

Require both a sorted result and a permutation of the input. An always-empty sort meets sortedness but not permutation; identity meets permutation but not sortedness.

## Proof

Prove that insertion preserves sortedness for an already-sorted input and preserves contents for any input. Induct on the outer sort only after these helper properties are available.

## Checking the specification

Compare adjacent ordering to a formulation using all in-range index pairs. Keep preconditions on indexing explicit, or default elements outside the list can make a false statement look provable.

## Alternative proof

Show the definitions equivalent or prove the alternate specification directly. Stability needs its own tagged-item property; sorting and permutation alone do not pin the order of equal keys.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
