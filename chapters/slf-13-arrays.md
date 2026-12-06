# Reasoning about Arrays

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/Arrays.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Split logical ranges with explicit bounds

Array predicates relate a logical sequence to consecutive cells plus any metadata required by the model. A proof of updating one position can split the sequence into a prefix, the cell at the selected index, and a suffix. Use a half-open range to avoid overlap at segment joins; state both size and bounds where the operation depends on them.

## Worked example

For `[8,9,10]` at base b and index 1, split `[b,b+3)` into `[b,b+1)`, the cell b+1, and `[b+2,b+3)`. Change only b+1, then reassemble a predicate for `[8,7,10]`. Check `i=0` and `i=length−1` because one fragment is empty.

## Check yourself

Why is writing index length not justified by the split? The exclusive end lies outside the owned data range; no owned cell exists for it.

[Run the local-ownership lab](../labs/slf/README.md)
