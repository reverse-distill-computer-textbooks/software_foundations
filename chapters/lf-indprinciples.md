# Induction Principles

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/IndPrinciples.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Generated eliminators

An inductive declaration produces a principle with a motive and one branch per constructor. For nat each branch describes what to prove at zero and successor.

## Polymorphism

A list principle is parameterized by the element type, not repeated for each type. The motive still ranges over actual lists.

## Identifying hypotheses

A constructor with two recursive premises gives two induction hypotheses. Nonrecursive fields are ordinary parameters.

## Tactic presentation

Inspect the generated principle when default induction selects the wrong binder or produces an unusable hypothesis. Supply a stronger motive if an index must vary.

## Principles for propositions

Induction on evidence follows constructors of the predicate. The less obvious alternative is induction over its index, which may require lifting evidence into the motive explicitly.

## Formal and informal reasoning

Write down exactly what is assumed for each recursive premise. This distinguishes induction over values from induction over potentially many proofs for one value.

## Explicit proof objects

Apply the eliminator to the motive and constructor branch terms. This is a checkable functional encoding of the argument presented by the tactic.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
