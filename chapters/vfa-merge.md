# Merge Sort, With Specification and Proof of Correctness

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/Merge.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Splitting

Split the list into sublists whose combined contents match the original, and whose lengths each decrease when the list has at least two elements.

## Merging

Pick the lesser head, then recur. A suitable measure is the sum of input lengths; after one head is removed the measure drops. Stability requires a deliberate tie rule and a split compatible with original order.

## Recursive sort

Use trivial base cases and combine recursively sorted splits. Coq's termination checker needs visible structural progress or a proved measure.

## Ordered output

Use local invariants that each input is ordered and the emitted head lies below subsequent candidates. This proof concerns values, not how many of them remain.

## Preserved contents

Use permutation or count preservation for split and merge separately. Soundly composing both results rules out vacuous “sorts” that discard data.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
