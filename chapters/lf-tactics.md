# More Basic Tactics

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/Tactics.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Applying lemmas

Match the conclusion of a lemma to the goal; the premises become new obligations. If a variable appears only in premises, provide the unmatched arguments explicitly.

## Constructor consequences

Injection derives argument equalities from equal constructed values; discriminate closes impossible equalities between distinct constructors. They solve different proof states.

## Working with hypotheses

Applying a lemma to a hypothesis transforms available evidence. Specialization instantiates a universal argument at a selected term; keep a copy if multiple instances will be needed.

## Strengthening induction

Generalize arguments that change during recursion before induction, otherwise the hypothesis can be too specialized to apply.

## Conditional rewrites

Rewriting with a conditional law introduces its premise as another goal. Establish that premise rather than assuming the tactic did it.

## Unfolding and evaluating

Unfold a definition when its abstraction obscures the next proof step; keep stable helper interfaces folded when a lemma already states their contract.

## Splitting computed expressions

Destruct with an equation to preserve how the branch arose, particularly when the original expression occurs in several hypotheses.

## Review and practice

Use the shape of the goal to choose a tactic; don't repeatedly try automation when you need a stronger induction statement.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
