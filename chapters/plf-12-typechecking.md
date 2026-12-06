# A Typechecker for STLC

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/Typechecking.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Prove the checker matches the judgment

Turning a declarative typing relation into executable code requires inspecting syntax and deciding structural equality of types. An annotated function type can be computed from the body under an extended context. In application, infer the function type, inspect that it is an arrow, and require the inferred argument type to match its domain. Compare types structurally, not just outer labels.

**Worked case.** A function expecting `Bool→Bool` can receive `λx:Bool. x`. An argument `λx:Bool. λy:Bool. x` still has an outer arrow but its codomain is an arrow, not Bool. The lab executes the corresponding simpler expression checker for natural numbers and booleans, and rejects mismatched branch types even if a known guard always chooses the well-typed branch.

**Check yourself.** State soundness and completeness separately. Soundness: returned T implies a derivation of type T. Completeness: a derivation of T implies the checker returns T (for this uniquely typed core). Extensions such as implicit subtyping can complicate uniqueness or require an expected type.

[Run the companion lab](../labs/plf/README.md)
