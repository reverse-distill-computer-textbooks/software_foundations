# Proof by Induction

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/Induction.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Separate compilation

Build imports in dependency order. A theorem becomes available in another module only under the logical path used during compilation.

## Natural-number induction

Prove the zero case, then prove successor using the property at the predecessor. State an invariant general enough to survive a recursive call; quantify changing arguments after induction when needed.

## Proofs inside proofs

Use a named assertion for an intermediate fact, prove it locally, and consume it by rewrite or apply. This keeps the main argument legible.

## Formal versus informal proofs

Both need a base, step, and induction hypothesis. Formal scripts additionally expose rewrite directions and binder order that informal notation can omit.

## Further exercises

Use an auxiliary arithmetic lemma to connect the recurrence to a closed form. The paired lab uses doubling, whose recurrence has a simple successor step.

## From naturals to binary and back

Numerical correctness concerns decode(encode(n))=n. Prove an increment–decode lemma first so the inductive step can reuse it.

## The opposite round trip

Encoding can choose a canonical form; decoding then re-encoding need not preserve redundant leading zeros. Compare canonical values rather than unjustifiably demanding syntactic equality.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
