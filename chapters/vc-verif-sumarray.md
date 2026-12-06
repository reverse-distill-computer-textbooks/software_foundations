# Introduction to Verifiable C

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Verif_sumarray.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Verified toolchain

Use CompCert's Clight translation and VST function reasoning. The proof concerns the modeled program and the compiler theorem's assumptions; it does not independently certify operating-system services, hardware, or incorrect compilation flags.

## Using the text

Read the C function and contract first, then the verification script. Distinguish facts in a funspec from arithmetic details established inside the proof.

## Array example

Represent memory as an allocated array and its logical contents as a list. A sum can be mathematically correct while overflowing a C accumulator; the contract must express the intended arithmetic and bounds.

## Workflow

Generate the Clight AST with the documented tool, assemble the specification environment, and prove a body judgment. Rebuild the AST after source changes.

## Beginning the proof

Identify the loop's counter, accumulator, and owned memory before running tactics. Use a small pure lemma to relate a visited prefix to the next element.

## API specification

Describe length and index bounds, readable share, layout, and return value. Use a precondition for nonoverflow if the result is intended to agree with unbounded arithmetic.

## Program environments

Vprog gives information about global variables; Gprog pairs program identifiers with their function specs. A call is checked against the registered spec, not inferred arbitrarily from the callee implementation.

## Body proof

The loop invariant connects i to the sum of the first i inputs, keeps i in range, and preserves readable array ownership. Bound every load and arithmetic expression separately.

## Globals and main

Account for global initializers and main's starting resources explicitly. A body theorem alone does not introduce runtime global state for free.

## Putting the pieces together

Check that all direct and external obligations are discharged under the chosen environment. Review any remaining axioms before describing the artifact as a closed proof.

## Further reading

Compare operational semantics, separation logic, and compiler correctness documentation to see which theorem provides which guarantee.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
