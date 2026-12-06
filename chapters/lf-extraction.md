# Extracting OCaml from Rocq

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/Extraction.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Extraction basics

With supported extraction, computational definitions map to OCaml and many proof terms or propositions disappear. Record which code is extracted and what must be linked by hand.

## Representing specific types

Replacing unary naturals with machine integers changes representation obligations. Guard overflow or choose a representation that preserves unbounded arithmetic.

## A complete pipeline

Build/prove the Rocq source, extract a named entry point, compile the generated file, and test the external interface. An I/O wrapper needs verification assumptions of its own.

## Discussion

Assess what belongs to the trusted boundary: compiler, extraction mappings, checked input, libraries, and runtime. Python/Rust in this companion are independent models, not Rocq extraction targets.

## Further practice

Compare a handwritten implementation to extracted output on shared test vectors without claiming testing proves all programs correspond.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
