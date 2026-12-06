# Specification of External malloc, free, exit Functions

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Spec_stdlib.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Abstract allocation predicate

Abstract memory-manager state records resources to be threaded through external calls. A proof cannot silently mint fresh ownership on a successful call.

## Specification interface

Malloc can fail; a nonnull result carries the agreed block and token; free consumes the required token and owned resources; exit need not return normally under its specification.

## Type-based allocation

Concrete requested types determine allocation size, layout, and applicable alignment. Convert between type-based and byte-level claims using a proved contract and compatible target information.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
