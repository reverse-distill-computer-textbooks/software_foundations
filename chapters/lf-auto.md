# More Automation

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/Auto.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Auto search

Auto explores current hypotheses and configured hints to bounded depth. Explicitly prove the important lemma even if a hint makes routine uses shorter.

## Looking up hypotheses

Proof search can find a hypothesis by its type; it will not invent an unstated invariant. Explain key proof state facts to future readers.

## Deferred arguments

Eapply and eauto introduce existential variables for later obligations to instantiate. Open constraints may remain even when intermediate subgoals look simple.

## Constraints

Inspect underconstrained metavariables before committing to a proof path. An explicit argument can unblock unification and reduce search.

## Equality solver

Congruence closure combines equalities and function congruence and can refute constructor clashes; it is not arithmetic or arbitrary algebraic rewriting.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
