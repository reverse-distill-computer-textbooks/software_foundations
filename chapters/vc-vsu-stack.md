# VSU Verification of the Stack Module

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/VSU_stack.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Source component

Use the linked stack implementation as the component body while keeping the exported stack predicate abstract to clients.

## Building a unit

Instantiate the APD with the concrete invariant and show the implementation fulfills the interface. Preserve ownership through node insertion and destruction.

## Internal proofs and environments

Package Vprog and Gprog with imports and private helpers. Prove body judgments under these environments; avoid leaking private helpers as public dependencies.

## Constructing the unit

Identify exports from proved definitions and imports that remain assumptions. The result is only composable if both sides agree on interface identities and specs.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
