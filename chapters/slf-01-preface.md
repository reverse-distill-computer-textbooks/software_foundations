# Introduction to the Course

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/Preface.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Focus on the owned portion of memory

Separation Logic proves properties of heap-manipulating programs without threading every unrelated location through every specification. Think of an assertion as a description of a resource, not just a Boolean fact about a global map. The frame principle lets a local proof be reused in a larger heap when the extra assertion is separate and the command cannot access that resource.

## Worked example

A store touches cell 7 in an owned heap. The same proof can run alongside an unrelated cell 12; the latter is carried by the frame, not repeated inside the procedure's contract.

## Check yourself

Is a successful Python/Rust run a proof of the frame rule? No. The separate Rocq proof covers one toy write and pointwise equality; the full rule relates semantics, specifications, and admissible frames.

[Run the local-ownership lab](../labs/slf/README.md)
