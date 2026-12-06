# Malloc/free/exit Programmed in C

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/VSU_stdlib2.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Concrete source

Replacing abstract external allocation with C opens a new verification obligation: show that its actual state-management strategy implements the original interface.

## Build support

Regenerate the concrete AST and record layout, globals, and imported dependencies before checking proof scripts.

## Allocation token

Tie deallocation permission to an allocation and its ownership conditions. The token is logical evidence, not a byte representation in the model.

## Instantiating the manager

Define a concrete memory-manager predicate that accounts for both stored metadata and available regions. Preserve it on all exits in scope.

## Global and function environments

Use matching Vprog and Gprog for compiled global names and helper contracts; a foreign helper still needs a declared import.

## Initial state and ingredients

Prove initializers establish the manager invariant. Import/export setup must match the version actually linked, including any externally assumed process action.

## Component construction

Package C routines, representations, and body theorems as a unit implementing the target contract. State any residual assumptions explicitly.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
