# Affine Separation Logic

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/Affine.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Know when resources may be discarded

Affine reasoning permits discarding resources satisfying the appropriate affinity conditions. This changes which consequence steps are admissible. It can model systems where unreachable resources become irrelevant, but should not be conflated with explicit deallocation guarantees or permission to ignore scarce obligations such as file handles. Compare exact and affine models carefully at postconditions.

## Worked example

If `a↦v * b↦w` describes a split, an affine setting where b's resource is droppable can weaken to ownership of a alone. In the finite exact-resource lab that implication does not follow: the b cell still exists in the map and is named by a separate framed resource.

## Check yourself

Does affineness mean duplicability? No. Dropping a resource and duplicating it are different permissions. Exclusive ownership of a mutable cell still cannot be copied.

[Run the local-ownership lab](../labs/slf/README.md)
