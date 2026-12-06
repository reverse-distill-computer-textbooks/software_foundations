# Linking with the Implemented Allocator

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/VSU_main2.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Alternate provider

Swap the earlier provider for the implementation while checking it matches the interface accepted by the main and client units.

## Restricting exports

A component can hide surplus helpers while retaining the public functions required for linkage. After restricting exports, verify all required imports are still resolved.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
