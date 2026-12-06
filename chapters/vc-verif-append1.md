# List Segments

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Verif_append1.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Append contract

Destructive append concatenates two independently owned lists into one. State the empty-first-list case and ensure disjoint input ownership.

## Segment predicate

An open segment stops just before its endpoint, so ownership excludes that endpoint cell. A segment can be joined with an independently owned tail that starts there.

## Body proof

Maintain split between traversed prefix and remaining suffix. When reaching the terminal cell, update its next field and recombine segment predicates into the target list.

## Additional segment practice

Prove empty segment, concatenation, and endpoint facts separately. Test each statement when the start equals the endpoint before asking automation to use it.

## Loop-free variants

Some segment manipulations can be understood with a one-step function. They isolate separation/recombination facts from loop invariants and are good first proof exercises.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
