# Graph Coloring

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/Color.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Graph model

Specify vertices and adjacency; ordinary proper coloring excludes self-loops and gives adjacent vertices distinct colors. State whether duplicate edges or dangling vertices are possible.

## Sets and finite maps

Compare sets extensionally, not by the list order chosen for enumeration. Removal or degree bounds use cardinality under the appropriate uniqueness hypotheses.

## Coloring algorithm

Choose vertices according to the finite model, remove one to shrink the problem, color recursively, then pick an available color. A termination proof can use strict reduction of the vertex set.

## Correctness

Check that old edges remain valid and the reinserted vertex differs from all assigned neighbors. A greedy algorithm need not minimize the number of colors.

## Test case

Use a triangle, a path, and an isolated vertex. Verify every edge; if claiming any optimality, present a separate lower-bound proof.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
