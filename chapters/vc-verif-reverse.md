# Linked Lists in Verifiable C

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Verif_reverse.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Running example

Pointer reversal reverses links in place. Keep an abstract model of the visited prefix and remaining suffix so the contract is not expressed as raw pointer syntax.

## Inductive list representation

An empty list corresponds to a null endpoint; a nonempty list owns its head fields and a separately owned remainder. This excludes apparent lists that share the same writable cell twice.

## Spatial hints

Normalize zero-length predicates and derive valid-pointer facts only when justified by the current ownership and share. Keep rewrite and saturation clues tied to particular predicates.

## Reverse specification

Start with ownership of a list and return ownership of the same abstract values in reverse order. A contract that only lists the output values can accidentally fail to promise resource preservation.

## Proof steps

Read through the current node before moving it between abstract segments; when links are updated, fold the representation predicate with its new endpoint.

## Loop invariant

Given prefix P and suffix S with P++S equal to the original list, one pointer owns reverse(P) and the other owns S. One iteration removes the first item of S and prepends that cell to the reversed prefix.

## Why separation logic

Disjoint ownership explains why mutating one current cell does not corrupt the remaining structure. An ordinary value-level equality does not establish the absence of interfering aliases.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
