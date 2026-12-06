# Simple Imperative Programs

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/Imp.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Expressions

An AST separates language syntax from its meaning. Evaluate arithmetic and Boolean operators recursively; prove an optimization preserves evaluation under every state, not merely on matching syntax.

## Rocq automation

Tacticals combine proof actions and solvers like lia discharge supported arithmetic obligations. Keep the key induction or rewrite invariant visible.

## Relational evaluation

Use inference constructors to specify when an expression evaluates to a value. Show both directions of equivalence with the executable evaluator.

## Variables and states

A state maps identifiers to naturals for this object language; updating a variable produces a state whose other observations are unchanged.

## Commands and notation

Commands combine assignment, sequence, conditionals, and loops. Parse convenience syntax into constructors before proving properties about commands.

## Command evaluation

A direct recursive while evaluator may fail termination checking. Big-step relational evaluation instead describes finite derivations, proving determinism by comparing derivations.

## Program reasoning

Derive an execution of a small program, then prove a transformation property. Absence of a big-step result does not by itself distinguish divergence from a missing rule in a different language.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
