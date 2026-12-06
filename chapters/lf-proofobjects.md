# The Curry–Howard Correspondence

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/ProofObjects.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Scripts and terms

A tactic script constructs a term, and the kernel checks that term against the proposition. A script does not facilitate a separate unofficial notion of truth.

## Quantifiers and implications

An implication proof is a function from proof of premise to proof of conclusion; universally quantified proof is a dependent function over values.

## Using tactics to construct terms

Tactics can construct ordinary data as well as proofs. The resulting object still must have its declared type.

## Inductive connectives

Conjunction builds a pair of evidence, disjunction a tagged alternative, and existential quantification a witness with dependent evidence. False has no constructors; True has one.

## Equality

Reflexivity is the constructor for identical endpoints. Elimination transports evidence across an equality; constructor inversion can be understood through dependent elimination.

## Trusted computing base

The kernel and explicit assumptions determine what a proof establishes. Automation can fail or be buggy without silently convincing the standard kernel to accept an ill-typed term.

## Proof irrelevance

Treating all proofs of one proposition as interchangeable is distinct from saying all proof expressions are definitionally identical; state the principle used.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
