# Linking the Verified Units with Main

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/VSU_main.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Main unit and spec

Main’s contract identifies its entry resources and observations. Prove the selected startup context satisfies it.

## Main body

Use exported module specifications to discharge calls and resource obligations. Do not prove correctness by reaching into hidden representations after linking.

## Whole component

Resolve imports against matching exports and avoid conflicting function/spec identities. Show the main and provider components form the intended executable assembly.

## Soundness

State exactly what linked behavior follows and what external axioms, target details, and initial conditions remain. A whole-program theorem is a theorem about a model, not a promise about unrelated platform services.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
