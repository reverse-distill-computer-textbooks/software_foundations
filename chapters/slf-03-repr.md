# Representation Predicates

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/Repr.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Separate the data abstraction from its shape in memory

A representation predicate relates a logical value to the concrete resources implementing it. For a list, the empty case has no nodes and often a distinguished null pointer. The nonempty case exposes one head cell and a disjoint predicate for the tail. Unfold only the part the procedure uses, then reassemble the abstraction after mutation.

## Worked example

For a logical list `[4,6]` represented by a head pointing to a tail, expose the head node, update its value to 7, leave its next field and tail resource intact, then fold the predicate for `[7,6]`. A client of the abstraction need not know which addresses held head and tail.

## Check yourself

Why must the head and tail use separation rather than ordinary conjunction? Exclusive ownership of those resources rules out treating one allocated cell as both nodes in this representation.

[Run the local-ownership lab](../labs/slf/README.md)
