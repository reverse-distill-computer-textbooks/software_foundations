# Binomial Queues

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/Binom.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Background

A binomial tree of rank k has 2^k nodes; a queue's forest rank occupancy resembles the bits of its size. This explains joining one pair of equal-rank trees as one carry.

## Program

Insert by merging an incoming singleton with occupied ranks until a free slot appears. Merge two forests using the same addition pattern; preserve heap priority when linking roots.

## Predicates

Track rank/shape, heap order, and abstract bag separately. Heap order does not imply rank correctness, and neither alone guarantees contents.

## Verifying operations

Prove link combines disjoint contents and preserves both shape and ordering, then propagate this through forest operations. Check abstraction on empty/small examples before finishing general proofs.

## Measurement

Branch and allocation overhead may dominate small workloads; compare mixed insertion/extraction and forest merges, not just one favorable operation.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
