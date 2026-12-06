# Reasoning about Records

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/Records.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Project a field without losing the others

A record predicate describes several field resources together and can preserve a representation-level invariant over their values. A local update can open one field and frame the others, but if the client promises a relation across fields, reassembly requires proving that relation too. Avoid deriving address alias properties from field names without a model of field layout.

## Worked example

A record carries `count=2` and `capacity=4` with `count≤capacity`. Incrementing count consumes only the owned count field, but the whole record assertion can be restored only by proving `3≤4`. Incrementing count from 4 without growing capacity violates the high-level contract despite a valid low-level write.

## Check yourself

Does owning a record pointer mean each field can be mutated independently? Not unless the representation exposes sufficient resources and the postcondition's relations still hold.

[Run the local-ownership lab](../labs/slf/README.md)
