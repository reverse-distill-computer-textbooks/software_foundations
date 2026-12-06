# Postscript and Bibliography

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Postscript.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Small examples

The examples teach proof structure, representation, and resource reasoning. Larger artifacts still need engineering around libraries, builds, and proof maintenance.

## Modules

Interfaces let clients survive implementation substitutions. Formal proofs should explicitly state which resources may cross module boundaries.

## Input and output

System interactions need specifications for external effects. Do not infer platform I/O guarantees from purely local memory proofs.

## Comparing tools

Static analyzers, functional verifiers, imperative verifiers, and foundational approaches make different precision and trust trade-offs. Choose by desired guarantee and available annotation budget.

## Conclusion

A foundational soundness result gives a path from proofs to a defined semantics. Actual claims still depend on the program, model, and assumptions tracked.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
