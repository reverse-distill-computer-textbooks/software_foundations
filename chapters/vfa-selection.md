# Selection Sort

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/Selection.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Program

Find the least member and its remainder, output the minimum, and repeat. Returning one occurrence at a time is crucial when a minimum is duplicated.

## Proof

Prove extraction lowers size by one and preserves the bag after reinsertion. Separately ensure the selected value is no greater than all remaining elements.

## General recursion

The remainder is shorter but not syntactically the original tail. Supply a decreasing length measure or use fuel with a sufficiency theorem. Termination and correctness are independent proof obligations.

## Multiset variant

Bag union turns extraction correctness into a singleton plus remainder equation; this is often simpler than manually composing individual swaps.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
