# Semantics of Weakest Preconditions

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/WPsem.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Specify which states suffice for a result assertion

The semantic weakest precondition for a term and result postcondition Q describes precisely the starting resources that make the specified triple valid. Its definition must commit to a treatment of termination, safety, and any external frame. Monotonicity means that weakening Q permits at least as many starting states.

## Worked example

For this toy write and a postcondition requiring `a↦9` with no unrelated cells, any owned old value at a can work, represented by `exists old, a↦old`. If the operation returns its previous value and Q requires 4, the precondition narrows to `a↦4`.

## Check yourself

Is the syntactic formula a generator emits necessarily the semantic weakest precondition? Not without a soundness argument; even sound generated conditions may be stronger than the semantic weakest one.

[Run the local-ownership lab](../labs/slf/README.md)
