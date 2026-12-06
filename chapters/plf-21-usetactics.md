# Using the Rocq Tactic Library

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/UseTactics.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Make your proof maintainable

Start with a proof that displays its key reasoning: induction on syntax, inversion on the last typing rule, a rewrite via an induction hypothesis. Introduce specialized automation for recurring steps after the structure is clear. Use names for hypotheses whose meaning matters instead of numbering generated goals; explain what a tactic finds, so readers can diagnose changes.

**Worked case.** In the lab theorem about addition folding, rewrite the two results using the subexpression hypotheses, then split on the transformed subtrees. Only the case where both are numerals computes a new literal. An arithmetic solver is not a substitute for that case split: the hard part is exposing the program transformation, not solving a linear equation.

**Check yourself.** Why can a local hint be better than a global one? It reduces accidental search branching and dependency on distant imports. The student can audit the intended rule in the small part of the proof that needs it.

[Run the companion lab](../labs/plf/README.md)
