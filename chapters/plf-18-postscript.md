# Postscript

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/Postscript.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Arrange the theorems as a dependency map

An executable evaluator lets you explore behavior. Proving its connection to a relation lets you reason about arbitrary runs using derivations. To show that rejection has a useful purpose, connect checking to typing and then typing to reduction. To justify code changes, relate an optimizer to the observation clients actually make. These are layers of trust, not alternatives.

**Worked case.** A small compiler exercise can start by specifying evaluation of a source expression and of an optimized tree. Add a theorem that folding preserves evaluations. Prove that the source checker accepts exactly the well-typed source fragment. After that, consider resources such as the trace of memory writes or execution time; a proof about result values alone does not constrain them.

**Check yourself.** Which theorem needs rebuilding if a compiler introduces side effects? Revisit the operational equivalence relation and its congruence and optimizer laws, because transformations that duplicated or erased pure expressions now have visible consequences.

[Run the companion lab](../labs/plf/README.md)
