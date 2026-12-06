# Red-Black Trees

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/Redblack.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Implementation

Local rotations and recolorings restore balance after insertion. The root can be normalized after recursive repair; choose cases that preserve inorder key order.

## Automating case analysis

Match on colors and shapes selectively. Let automation clear routine constructors, but document the few rotation cases and their obligations.

## BST order

Prove each rotation preserves search ordering separately from red/black shape rules. A perfectly balanced but unordered tree is still not a valid search tree.

## Verification

Track equal black height on downward paths and absence of adjacent red nodes. A recursive insertion helper can produce a restricted temporary violation that its parent repairs.

## Efficiency

No adjacent red nodes bounds total height in terms of black height, and uniform black height relates minimum subtree size to depth. This yields logarithmic height for valid trees.

## Extraction performance

Measure comparable implementations and inputs, including sorted insertion and randomized insertion, to see where asymptotic guarantees matter in practice.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
