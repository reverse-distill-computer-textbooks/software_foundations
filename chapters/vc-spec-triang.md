# VSU Specification of the Triang Module

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Spec_triang.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Specification plan

Use an explicit abstract arithmetic contract and state necessary resources.

## Abstract predicate declaration

Record the abstracts needed by the client without binding it to a concrete allocation or stack shape. An interface can leave some representations entirely internal.

## Abstract specification interface

Expose the entry points and return value guarantees, and list imported assumptions from Stack. Use integer range preconditions where the exact mathematical result must fit.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
