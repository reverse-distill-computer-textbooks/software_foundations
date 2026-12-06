# Type Systems

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/Types.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Use progress and preservation together

Typing is a relation between syntax and types. Progress says a closed well-typed term is a value or steps. Preservation says the step keeps its type. Proving both yields safety along any finite evaluation prefix by induction on the step sequence. Canonical forms bridge a syntactic type to the shape of a value. For addition, a closed value known to have numeric type cannot be a boolean.

**Worked case.** Type `if true then 5+6 else 0` as Nat: the guard has Bool, both branches Nat. Reduction selects `5+6`, then gives `11`, each time retaining Nat. Change the unselected branch to `false` and the simple typechecker rejects it, although this one run still returns 11. Soundness does not require accepting every term that happens to work.

**Check yourself.** Why isn't preservation enough? A language that never takes a step satisfies preservation vacuously, but can get stuck on every nonvalue. Why isn't progress enough? A first step could return an ill-typed term whose later steps are not covered.

[Run the companion lab](../labs/plf/README.md)
