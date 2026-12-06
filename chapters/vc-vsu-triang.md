# VSU Verification of the Triang Module

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/VSU_triang.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Imports

Use only the public Stack and allocator interfaces. Abstraction means not assuming the representation can be unfolded in the client proof.

## Component parameters

Make funspec and predicate parameters explicit and link the client’s proof to those contracts. This allows alternate providers without rewriting the client proof.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
