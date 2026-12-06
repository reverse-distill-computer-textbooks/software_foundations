# Binary Search Trees

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/SearchTree.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## BST implementation

Compare the sought key to a node's key, descend left or right, or replace the value on equality. Search assumes the tree was built under ordering rules.

## BST invariant

Every key in the left subtree must be smaller and every key in the right larger. Parent-child comparisons alone are insufficient because deeper descendants can violate an ancestor bound.

## Correct operations

Prove insert keeps the invariant and updates the abstract lookup at the chosen key; prove observations at other keys unchanged.

## Functional relationship

A higher-order map specifies meaning independently of representation. Use equivalent observations, not equality of Rust or Rocq object addresses.

## Elements traversal

Inorder traversal lists left, node, right. Show it recovers the same bindings, that keys are sorted under the invariant, and that they are unique under strict ordering.

## Efficient traversal

Naive concatenations may copy long prefixes. An accumulator can construct the same sequence without repeated whole-list appends; prove its generalized accumulator contract.

## Algebraic elements spec

Describe how output changes after insert (overwrite an existing association or add one in key order). Relating two operation views catches subtle duplicate-key mistakes.

## Model-based spec

An abstraction relation ties a tree to a key-value function or ordered list. Prove each concrete operation simulates the abstract operation.

## Alternative abstraction

Choose an abstraction that makes client observations easy to express. A convenient formula may still require stronger representation assumptions for update lemmas.

## Efficiency

A height-h tree needs O(h) comparisons for search. Inserting ascending keys into an unbalanced tree can make h linear; average-case assumptions are not invariant guarantees.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
