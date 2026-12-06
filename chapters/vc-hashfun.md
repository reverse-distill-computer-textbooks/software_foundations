# Functional Model of Hash Tables

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Hashfun.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Pure model

Separate abstract counts at a key from bucket layout and hash calculation. Model collisions by distinct keys in one bucket, not equal keys.

## Model correctness

Prove increment increases exactly the requested count and preserves all other counts. An absent key has default zero; duplicate concrete cells can violate this abstraction.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
