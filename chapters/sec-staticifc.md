# Information-Flow-Control Type Systems

Independent study notes for [Software Foundations, Security Foundations v1.2](https://softwarefoundations.cis.upenn.edu/secf-current/StaticIFC.html). Original headings follow the official topic order, grouping related subtopics. Coverage is defensive and conceptual; no exploit or attack reproduction material is included.

## Recap and security labels

Set an observation boundary before assigning labels. Confidentiality labels govern information movement; they do not themselves enforce authorization or data integrity.

## Labeling expressions

Join labels from dependencies, so any confidential operand conservatively raises the expression's label. Prove soundness of the executable labeler separately from syntactic inference correctness.

## Arithmetic and Boolean typing

Structural induction shows that public-typed expressions produce equal results in low-equivalent stores. Boolean conditions matter because control decisions can also affect the public result.

## Strict branch policy

One conservative design requires public branch conditions and prevents high expressions from flowing to low variables. This is simple to justify, but rejects some code that satisfies weaker output-only guarantees.

## Checking explicit and implicit flow

An assignment's input expression is not its whole dependency: control context contributes a program-counter label. Verify both before permitting a public store update.

## Permitting secret branching safely

A system can permit restricted confidential branches while forbidding public effects under a confidential program counter. Execution pairs may follow different command paths; prove preservation of public state on each.

## Termination-sensitive type system

Combine results about low-equivalence of outcomes with proof of equitermination under the stricter typing discipline. Check where a loop's guard and body affect the stronger property.

## Partitioning

Separate commands by permitted observations when justified by the model. Partitioning adds a preservation theorem; it is not guaranteed by renaming variables or splitting files.

## Control-flow observations

An instrumented semantics may include branch events in the observation projection. A proof about final output does not establish equality of these traces.

## Public output events

If the language gains public output, include output payload and event order in the policy. Revisit expression, command, and whole-system proof obligations.

## Companion lab

[Run the Python/Rust models and check the Rocq theorem](../labs/sec/README.md). The example concerns separate public and private counters; it models public outputs only.
