# Appendix: minimal soundness construction

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/LibSepMinimal.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Isolate the smallest proof kernel for the example

Working through a minimal semantics exposes exactly where disjointness, heap preservation and observation mode enter a proof. It is a useful check against a large tactic infrastructure, but conclusions transfer only when the systems have compatible assumptions.

## Worked example

The lab proves a `write_merge_local` equality for one owned-cell update. At the target address both sides return the new value; at any other address they perform the same original lookup. A separate theorem shows the new owned heap remains disjoint from the frame. Neither theorem quantifies over arbitrary commands.

## Check yourself

Which new proof is needed if write is replaced by a read-then-update of multiple addresses? Show each read/write footprint is inside the owned resource and that composing steps preserves the disjointness required by the next step.

[Run the local-ownership lab](../labs/slf/README.md)
