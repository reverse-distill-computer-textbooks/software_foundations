# A Formal Development of the Curry–Howard Correspondence

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/CurryHoward.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Logic

Represent formulas and proof judgments as data in Rocq. An object-logic implication is syntax, distinct from the host's implication.

## Programs

Represent variable, abstraction, and application syntax. Type checking uses context lookup; names or de Bruijn indices require a stated binding convention.

## The correspondence

Assumptions map to variable lookup, implication introduction to λ, and elimination to application. Prove the translation respects every source derivation.

## Richer syntax

Products model conjunction, sums model disjunction, and an empty type models falsehood. Program terms must include the corresponding constructors and eliminators.

## Reverse direction

A well-typed term in the given object calculus gives a derivable proposition under its translation. Host-language type safety alone does not prove this theorem.

## Extensions

Effects, control, dependent types, and classical proof principles require new translation choices; do not assume all host constructs preserve the original correspondence.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
