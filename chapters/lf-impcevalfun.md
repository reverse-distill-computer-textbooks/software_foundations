# An Evaluation Function for Imp

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/ImpCEvalFun.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Why the direct attempt fails

Recursing on a while command after executing its body does not use a structurally smaller syntax tree.

## Use a step index

Recurse on decreasing fuel and return an option. Fuel exhaustion is a result of this bounded attempt, not proof of divergence.

## Connections with the relation

Soundness relates every successful fuel-bound run to the evaluation relation. Completeness says every finite derivation succeeds with sufficiently large fuel.

## Determinism again

Prove a successful result persists as fuel grows; compare two runs using a common large bound. This is a route to determinism of the relation.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
