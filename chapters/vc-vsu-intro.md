# Introduction to Verified Software Units

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/VSU_intro.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Single-module result

Earlier proofs can assemble one environment for mutually known helpers. This is simpler than separate components but limits independent replacement.

## Modular step

A verified software unit exposes imports and exports while hiding its internal proofs and representation. It reasons about supplied interfaces rather than depending on private implementation.

## Stack and arithmetic client

Replace a direct proof dependency on stack cells with an abstract Stack/Triang interface. Make any allocator dependency explicit so the linkage obligations can be checked.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
