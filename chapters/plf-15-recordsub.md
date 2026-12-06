# Subtyping with Records

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/RecordSub.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Know which clients can be forgotten

Read-only records can support width subtyping (omit surplus fields), depth subtyping (widen a field type), and permutation (if order is observationally irrelevant). Subsumption permits type-level forgetting; it does not normally delete fields at runtime. Static lookup and subtyping must jointly imply that any field requested by a consumer remains available with a compatible type.

**Worked case.** A record `{pet: Cat, id: Nat}` can be passed where `{pet: Animal}` is expected if fields are immutable. A client projecting `pet` only needs an Animal, not knowledge of `id`. But widening a mutable nested component such as `{slot: Ref Cat}` to `{slot: Ref Animal}` is unsafe: that would grant a write larger than the actual slot can hold.

**Check yourself.** Why not prove preservation by immediate inspection of the application's left subterm's displayed type? Subsumption may hide a more informative function type. Inversion must recover enough domain/codomain information, including the right subtype constraints, to justify the substitution step.

[Run the companion lab](../labs/plf/README.md)
