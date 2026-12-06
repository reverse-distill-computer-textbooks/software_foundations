# A Streamlined Treatment of Automation

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/AltAuto.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Tacticals

Try suppresses failure, semicolon sequences over generated goals, and repeat applies a tactic until it no longer succeeds. Misusing them can hide failures or create nontermination.

## Reducing dependence on names

Assumption, contradiction, subst, and constructor use proof-state structure; they can resist simple renamings without making the argument opaque.

## Automatic solvers

Lia targets linear arithmetic, congruence targets equality closure, and intuition rearranges propositional structure. Match the solver to its fragment.

## Search

Auto uses hypotheses and hints; eauto can defer instantiation. Prefer narrowly scoped hints to avoid slow or fragile global search.

## Ltac composition

Functions and goal patterns automate proof families; make pattern selection and failure cases explicit enough to debug.

## Review

If automation fails, inspect the remaining goal and isolate a lemma, then rerun with the narrower context. A verified term still comes from the kernel, regardless of how it was found.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
