# A Client of the Stack Functions

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Verif_triang.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Integer reasoning

Mathematical integers are unbounded; machine arithmetic has a defined range, modular behavior for applicable unsigned arithmetic, and constraints on signed operations. Prove the intended exact result fits before replacing mathematical operations by C expressions.

## Client specifications

A triangular-number client can use a stack without seeing memory links. It needs stack operation behavior plus an arithmetic bound and suitable integer domain.

## Client body proofs

Relate the abstract stack to pending values and the accumulator to values already removed. Combine the API postconditions with algebra, not concrete pointer facts.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
