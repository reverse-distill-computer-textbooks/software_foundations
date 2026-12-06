# Heap Predicates

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/Hprop.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Distinguish ordinary facts from owned resources

A heap predicate is a proposition indexed by a heap. The empty assertion describes the empty heap, a points-to assertion describes a singleton mapping, and separating conjunction describes a disjoint split whose union is the current heap. Existentials hide representation details such as the concrete address of a tail. Check the exact pure-assertion convention: in an exact-resource model a pure assertion can describe a fact on the empty heap.

## Worked example

A concrete map `{4:8, 9:0}` supports `4↦8 * 9↦0` via two singleton witnesses. It does not support `4↦8 * 4↦8`, even though `4↦8` and `4↦8` could coincide as ordinary propositions about one heap.

## Check yourself

Does swapping the two sides of `*` change satisfiability? No for disjoint finite maps; exchange the two fragments and use commutativity of their union.

[Run the local-ownership lab](../labs/slf/README.md)
