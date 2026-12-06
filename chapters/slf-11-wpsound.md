# Soundness of the WP Generator

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/WPsound.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Connect generated obligations to semantic triples

A soundness proof shows that satisfying a generated condition is sufficient for the promised semantics. Induct on the generator's syntax, or a relation describing formulas; for each constructor use the matching semantic rule. Generalize over the environment and result assertion so that the application or let case can invoke the induction hypotheses under a new continuation.

## Worked example

For a generated sequence condition, apply the first induction hypothesis to the generated condition for the second command. It supplies exactly the resources needed by the second induction hypothesis. This proof does not require that the generator outputs the weakest expressible condition.

## Check yourself

Why test provably ill-specified programs too? A generator returning an impossible precondition everywhere is vacuously sound. Useful tests expose bad strength or tooling even when soundness by itself cannot.

[Run the local-ownership lab](../labs/slf/README.md)
