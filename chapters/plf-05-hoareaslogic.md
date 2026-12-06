# Hoare Logic as a Logic

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/HoareAsLogic.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Separate truth from derivability

Semantic validity quantifies over executions. Syntactic derivability is a proof tree built with judgment rules. The two are not interchangeable until proved related: soundness sends proof trees to validity, and completeness asks if any semantically valid statement can be derived. Proofs of consequence require an assertion logic that can express and justify intermediate facts. A relative completeness statement is not a total automatic theorem prover.

**Worked case.** A sequence with a command that can terminate has a semantic weakest liberal precondition `fun s => every result from s satisfies Q`. Derivational completeness can use predicates of this sort as intermediate assertions. But a restricted assertion syntax might not express them, or a tactic might not be able to find the proof.

**Check yourself.** Does a syntax-directed generator plus a sound solver make validity decidable? Not in general. The solver can fail to prove a valid obligation, the language can encode nontermination, and unrestricted assertions can contain undecidable formulas.

[Run the companion lab](../labs/plf/README.md)
