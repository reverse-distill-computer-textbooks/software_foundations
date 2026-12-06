# Axiomatization of malloc/free/exit

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/VSU_stdlib.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## External functions

An axiomatized external provider promises behavior but does not supply a proof of implementation. Identify it in every final soundness statement.

## Unit ingredients

Assemble the external funspec symbols and abstract resource predicates with the appropriate imports and exports.

## Component construction

Construct an interface-compatible provider and retain its assumptions. Successful linking does not discharge axioms automatically.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
