# Preface

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Preface.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Welcome

Verifiable C asks what a C routine does under explicit preconditions, not merely whether sampled inputs avoid failure. The formal semantics and proof checker define the precise boundary.

## Practical setup

Use the upstream release instructions to obtain matching Rocq, VST, and CompCert. Compile in dependency order; copying an AST from another configuration invalidates the link between the proved body and intended build.

## Credits

Keep upstream examples and proofs attributed to their authors; independent models below do not copy their C code.

## Checking the VST version

Version or target mismatches may show up as changed imports, layouts, or theorem statements. Diagnose the build before interpreting proof obligations.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
