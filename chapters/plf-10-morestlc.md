# Extensions to STLC

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/MoreStlc.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Extend syntax, typing, and dynamics together

Products combine both components; sums choose a tagged alternative and require a branch for each tag; a list case can expose its head and tail. Unit provides a value with essentially no payload. A let-binding names an evaluated expression result once. To extend the calculus, add not just syntax but values, reduction contexts or rules, type formation and typing, and new canonical-form or inversion lemmas.

**Worked case.** The term `case (inr true) of inl n => false | inr b => b` can type at Bool if its sum annotation is `Nat + Bool`. Taking the right branch substitutes `true` for `b`. A pair projection has a different canonical form: the value contains both components and there is no alternative branch. Hide an unrecognized tag and progress breaks; give branch results distinct types and preservation can fail unless a coherent common type is represented.

**Check yourself.** Adding a typed fixed-point operator can retain preservation and progress. Does it retain normalization? No: `fix f. f` can unfold forever. Keep safety and termination separate.

[Run the companion lab](../labs/plf/README.md)
