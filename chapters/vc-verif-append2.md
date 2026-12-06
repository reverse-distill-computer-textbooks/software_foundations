# Magic Wand and Partial Data Structures

Independent notes for [Software Foundations, Verifiable C v2.1](https://softwarefoundations.cis.upenn.edu/vc-current/Verif_append2.html). Original explanatory headings follow the chapter's topics, grouping closely related sections. Use the upstream book for actual VST proof scripts and full formal definitions.

## Separating implication

A wand P −∗ Q means supplying a disjoint resource satisfying P allows recovery of Q. This is a spatial connective, not ordinary Boolean implication.

## Wand-based segments

Treat the traversed prefix as a context waiting for an endpoint tail. Filling the hole reconstructs the whole list; the wand stores the missing link between local and global resources.

## Append proof with a wand

As the traversal advances, compose another local cell into the context. At the splice point, apply the context to the new tail and recover ownership of the concatenation.

## Frame as wand

The wand can describe how a focused proof rejoins its untouched surroundings. Generalize only the resource expected at the hole, not every property of the whole state.

## Linked-list box case

An extra pointer location can be modeled as part of the surrounding context. Explicitly track which link may be replaced and which link is only observed.

## Comparing segment styles

Inductive segments give concrete step structure; wands package a reconstruction rule. Avoid treating them as definitionally equal; prove the conversions actually used.

## Companion lab

[Model an in-place reversal invariant in Python, Rust, and Rocq](../labs/vc/README.md). The proof only establishes the abstract list equation, not C memory safety.
