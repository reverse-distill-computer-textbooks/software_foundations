# Polymorphism and Higher-Order Functions

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/Poly.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Polymorphism

Type-parameterize list, pair, and option definitions rather than copying them for each element kind. A generic sequence algorithm can rearrange elements without knowing their arithmetic.

## Functions as data

Map transforms elements without changing shape, filter changes membership according to a predicate, and fold accumulates using a user-supplied operation. Order matters for non-associative folds. A closure can capture a threshold for later filtering.

## More practice

Distinguish generic types from implicit arguments; if inference needs help, give a function's expected type. Church numerals represent repeated application, not a primitive integer representation.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
