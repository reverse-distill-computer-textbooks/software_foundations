# The Magic Wand and Other Operators

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/Wand.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Use the wand as a residual resource obligation

The separating implication `A −* B` on heap h says that every heap fragment disjoint from h and satisfying A can be adjoined to h to produce a heap satisfying B. Thus `A * (A −* B)` entails B; this adjunction is about disjoint extension, unlike ordinary material implication on one heap.

## Worked example

After removing an owned head node from a list representation, the rest of the resources may be described by a wand from the needed head cell to the full representation. Later supplying an appropriate reestablished head cell permits reconstruction.

## Check yourself

Is `A −* B` true on a heap when no disjoint extension can satisfy A? Yes under the usual universal interpretation. To apply elimination you must actually provide the disjoint A resource.

[Run the local-ownership lab](../labs/slf/README.md)
