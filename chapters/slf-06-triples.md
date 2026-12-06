# Structural Reasoning Rules

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/Triples.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Apply the frame rule under locality

A triple can be strengthened on input and weakened on output via entailments. The frame rule carries untouched disjoint resources around a local triple, allowing larger callers to reuse small contracts. The semantic justification must account for the actual operational model. Merely adding a set of addresses to both sides is not sufficient if the command can inspect or modify them.

## Worked example

In the lab, `framed_write(owned,frame,a,v)` requires a present in owned and disjoint domains. The write changes one owned key and recombines the fragments. This witnesses a narrow semantic rule, not a theorem for allocation, interference, or anonymous footprints.

## Check yourself

Can a global heap-size query be treated as local merely because it writes no memory? No. Framing extra cells can change its result, so a theorem using the same returned value would not be sound for that operation.

[Run the local-ownership lab](../labs/slf/README.md)
