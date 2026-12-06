# Number Representations and Efficient Lookup Tables

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/Trie.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Functional cost

Repeated searches through immutable lists can dominate runtime; individually cheap operations do not imply a cheap nested loop.

## Slow baseline

Establish a cost baseline before replacing representations. Separate time spent interpreting unary numerals from actual data-structure search work.

## Binary positives

Use binary constructors for positive values and Z for signed arithmetic. Replacing unary arithmetic can convert linear-in-value traversals into operations in the bit length; quantify each nested-loop improvement separately.

## Trie table

Use one bit to choose a branch per level and store values in nodes that distinguish key ends. Search time is bounded by key bit length rather than the number of inserted bindings.

## Correctness

Prove same-key lookup after insert and distinct-key preservation. A bijection between internal positive keys and external naturals permits an abstract table interface; test both directions so zero and off-by-one mistakes are caught.

## Conclusion

Changing both numeric representation and lookup structure can remove different factors. Benchmark them separately to see which improved.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
