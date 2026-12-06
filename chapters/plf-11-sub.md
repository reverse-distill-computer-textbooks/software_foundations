# Subtyping

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/Sub.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Give each position the right variance

Subsumption changes the type available to the caller, not the runtime value. If a term has type S and S is a subtype of T, consumers that expect T may use it. Function inputs are contravariant; outputs are covariant. Reason by the caller's contract, not by visual similarity of the two arrows. Inversion has to account for the possibility that a typing derivation ends in subsumption.

**Worked case.** If Cat <: Animal, an `Animal → Cat` function can be used where `Cat → Animal` is expected: it can accept any supplied cat and its actual result is an animal. The converse fails. A `Cat → Animal` function used by an `Animal → Cat` client would accept too few arguments and promise the client too much about its result.

**Check yourself.** Why can't you simply remove transitivity from the specification and stop worrying about it? A syntax-directed algorithm can avoid an explicit transitivity rule, but it must still establish equivalence to the intended declarative system, often proving transitivity admissible.

[Run the companion lab](../labs/plf/README.md)
