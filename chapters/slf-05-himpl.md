# Heap Entailment

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/Himpl.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Treat an entailment as valid on every heap

Entailment means every heap satisfying the left predicate also satisfies the right. To prove it, transform witnesses, move pure facts into the logical context, and rearrange separating conjunction. Both directions give equivalence. Distinct resource shapes cannot be cancelled just because their values happen to match.

## Worked example

From `a↦7 * (b↦2 * c↦5)` derive `(c↦5 * a↦7) * b↦2`. The proof only reorders and reassociates the same three fragments. In exact logic, it does not derive `b↦2` alone: that assertion would require the whole heap to be solely b.

## Check yourself

Why does entailment cancellation need care when an existential address has not been instantiated? Matching one guessed location can miss the proof; first expose or choose a witness compatible with the ownership decomposition.

[Run the local-ownership lab](../labs/slf/README.md)
