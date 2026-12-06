# Inductively Defined Propositions

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/IndProp.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Declaring evidence

A derivation is a finite tree made by constructors. Agreement of constructors with intuitive meaning must be proved; defining a predicate about Collatz reachability does not prove it for every input.

## Consuming evidence

Inversion rules out impossible constructor/index combinations. Induction on evidence provides a hypothesis for each recursive premise, unlike induction on a numeric index.

## Relation practice

For transitivity, build a new derivation that composes the existing evidence. For permutation, prove preservation of observables such as length without confusing it with list equality.

## Regular expressions

Define matching by constructors for literals, union, concatenation, and star. Using remember can retain equations when inducting on an expression with a fixed shape. Pumping arguments require decompositions of matching evidence, not pattern tests alone.

## Reflection case study

A reflecting inductive type connects Boolean branch choice to positive or negative propositional evidence. This makes computation usable in proofs without repeated hand translation.

## Matcher practice

A verified matcher needs both soundness (accepted implies matches) and completeness (matches implies accepted). Choose a recursion measure that decreases even for stars accepting empty strings.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
