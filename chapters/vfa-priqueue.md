# Priority Queues

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/Priqueue.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Interface

Specify insertion and removal of a highest-priority element; state tie policy if clients depend on it. Equal priorities can legitimately admit multiple correct results.

## Implementation

Separate algebraic priority comparisons from payload ordering. Include behavior of extraction from an empty queue and costs of finding the maximum.

## Queue predicates

State a representation invariant, an abstraction relation to a bag of entries, and operation laws. Show extraction returns a maximal item and leaves exactly all other occurrences. Sanity-check empty and duplicate cases.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
