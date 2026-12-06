# Logic in Rocq

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/Logic.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Connectives

Evidence for conjunction is a pair of proofs; for disjunction it chooses a side; for an existential it supplies a witness and evidence. Negation maps an assumption to False; True has trivial evidence.

## Recap

Building and consuming a connective use different steps. Splitting a goal P∧Q and destructing a hypothesis P∧Q are complementary.

## Propositions as definitions

Define reusable predicates such as “this lookup succeeded” and compose them with the same binding rules used for data-level definitions.

## Applying theorems

A theorem with universal variables is a function from arguments to evidence; specialize it to the actual object before rewriting.

## Decidable properties

A Boolean test can drive computation, while a reflection theorem relates its return value to a proposition. Test results alone are not a proof of correspondence.

## What logic supplies

Pointwise equality of functions is distinct from definitional equality. Extensionality and classical principles must be acknowledged when assumed; constructive existence requires a witness proof.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
