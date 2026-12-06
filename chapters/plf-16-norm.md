# Normalization of STLC

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/Norm.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Use a stronger induction predicate

Safety is not a claim about termination. For the recursion-free simply typed calculus, a logical relation supplies the stronger induction hypothesis. At a base type, membership demands normalization and appropriate typing. At an arrow, go beyond “this term alone reaches a value”: require that applying it to any related argument produces a related result. Define the predicate recursively on types, then prove every typed term satisfies it under a related closing substitution.

**Worked case.** A term representing the identity function is already a value, but that observation alone does not prove the application of every closed bound argument terminates. In the logical relation proof, reducing `(λx:T. x) v` yields `v`; membership of the argument supplies the needed result property. For open bodies, the environment maps each free variable to a related closed term, and application composes the argument and function facts.

**Check yourself.** Does finite success of the lab on thousands of terms prove normalization? No. The bound and generator omit arbitrary terms, and the lab's Nat/Bool expression grammar has no lambda terms. The logical relation proves a universal statement in the specified STLC.

[Run the companion lab](../labs/plf/README.md)
