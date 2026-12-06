# Conclusion and Perspectives

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/Postscript.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Use a compact proof for a strong contract

The discipline is to specify a procedure by its footprint and its logical effect, compose specifications with resource rules, and automate predictable book-keeping. Stronger features such as concurrent resources, shared ownership, effectful invariants, and resource protocols require additional principles and careful semantics. The starter lab intentionally excludes them.

## Worked example

A project can begin with a pure lookup behavior, then a local write with disjoint framing. Adding two concurrent writers changes the specification problem: ownership transfer, synchronization, and schedule interactions may now matter. A single-threaded frame proof is not evidence that two writes are race-free.

## Check yourself

What should a proof exercise report besides its theorem name? State which operations and semantics its model includes and which assumptions remain external.

[Run the local-ownership lab](../labs/slf/README.md)
