# Properties of Relations

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/Rel.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Relations

A binary relation is a predicate on an ordered pair; its type does not imply symmetry, totality, or computability.

## Properties

Reflexivity covers diagonal pairs, symmetry flips a witness, and transitivity composes evidence. Antisymmetry is not the same as failure of symmetry.

## Reflexive and transitive closure

Include a zero-step path and finite compositions of edges. The least such relation excludes unrelated pairs. Proof by path length can be convenient even when executable reachability uses a queue.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
