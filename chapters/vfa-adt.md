# Abstract Data Types

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/ADT.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Table interface

Specify operations and observational laws before selecting a representation. For example, the last write at a key controls lookup.

## Function implementation

An update can wrap an earlier function. It is simple to verify, but lookup may walk every update.

## List implementation

Store bindings in an association list. Searching newest first makes shadowing predictable, while elements may require filtering older entries.

## BST implementation

A well-formed search tree can implement the same interface while offering efficient lookup at modest height. Only the preservation proof may assume invariants initially established by constructors.

## Enumerating entries

A first interface can promise only lookup agreement. A useful revised one additionally clarifies key uniqueness and absence of stale bindings; order is either stated or intentionally unspecified.

## Encapsulation

Hide constructors and internal representations through modules. Verified callers cannot manually construct an invalid representation using only the public interface.

## Model-based verification

Relate concrete state to a simple mathematical model, then commute each operation with the abstraction. Prove the relation is initialized and preserved.

## ADT verification recap

Separate translation to public observations from representation safety and complexity. Different implementations can refine the same interface.

## Queue interface

A FIFO removes the oldest enqueued item. A two-list representation can move the reversed back list into the front list only when needed; use amortized, not worst-case, bounds for this transfer.

## Subset types

Pair a value with proof of a property: an even natural, vector-like length invariant, or valid BST. This prevents constructing illegal inputs through ordinary typed interfaces, unless explicit assumptions escape the proof.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
