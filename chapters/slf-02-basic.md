# Basic Proofs in Separation Logic

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/Basic.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Track the remainder after every operation

Heap triples associate a command with a precondition and postcondition that may mention its returned value. If a command's footprint is present inside a larger assertion, split off the remaining disjoint resource and appeal to a frame rule. Sequential composition consumes the exact heap facts that the previous command produces; an old cell value generally cannot be reused after mutation.

## Worked example

With `a↦3 * b↦8`, load `a`, then write `a+1`; the result is `a↦4 * b↦8`. Loading does not consume ownership. Writing replaces the content described by the same owned location.

## Check yourself

Can a caller frame `a↦9` while passing `a↦3`? No. Both demand exclusive ownership of a, so the separating conjunction is unsatisfiable.

[Run the local-ownership lab](../labs/slf/README.md)
