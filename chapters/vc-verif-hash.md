# Correctness Proof of hash.c

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Verif_hash.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Function contracts

Specify inputs, string ownership, allocator resources, and the count map independently. State bounds that connect machine index arithmetic with abstract bucket lookup.

## Helpers for hashing, copying, and allocation

Prove hash output gives usable bucket indices after reduction, string copy preserves content and termination, and a new cell establishes the intended fields and ownership.

## Table creation

Initialize every bucket predicted by the representation predicate. Prove the corresponding abstract table is empty, not just that the top-level pointer is nonnull.

## Lookup

Ensure the chosen list represents exactly its bucket, then compare abstract keys within that chain. A missing key in a correctly traversed bucket returns the default count.

## Incrementing a chain

Distinguish an equal key, a different key, and the end of the chain. The invariant connects traversed prefix and remaining cells so inserting or updating one does not disturb other keys.

## Field compatibility

Alignment, object bounds, and field layout are preconditions for a readable/writable C object at that path. Recover them from appropriate spatial evidence rather than assuming every pointer-shaped value is usable.

## Whole-table increment

Reassemble the changed chain with unchanged other buckets, prove well-formed key placement, and translate back to the abstract count-map update.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
