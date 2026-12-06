# Stack ADT Implemented by Linked Lists

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Verif_stack.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Verification plan

Write the abstract stack behavior and then choose a heap representation. A concrete node chain is not part of the public contract unless clients genuinely need it.

## Malloc and free

Successful allocation supplies a fresh block and ownership evidence under the allocator contract. Free requires the matching allocation permission and appropriate resources; account for failure and null separately.

## Linked-list predicate

Store the top value and next link with ownership of the tail. The spatial product excludes overlapping owned cells that would make destructive update invalid.

## Stack representation

A stack header can reference the top node, while an abstract list describes order. Keeping the representation opaque permits a different internal design later.

## Operation specs

Push adds one top element; pop needs either a nonempty precondition or a separate empty outcome. Each operation returns an updated abstract stack and preserves caller-owned frame resources.

## Body proofs

For push, unfold the old head only when needed; for pop, transfer the old top's resources back to the allocator and rebuild the predicate about the remaining stack.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
