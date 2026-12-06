# VSU Specification of the Stack Module

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Spec_stack.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Specification plan

Characterize the stack through abstract observations; make its lifetime and operation preconditions visible without exposing raw nodes.

## Abstract predicate declaration

An APD names the representation predicate interface and any needed laws. Implementations instantiate it; clients depend on the name and laws rather than the internal definition.

## Abstract specification interface

An ASI collects the function specifications that refer to the abstract predicate. Distinguish what gets exported from stronger helper facts private to the implementation.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
