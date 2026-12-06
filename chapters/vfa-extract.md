# Running Coq Programs in OCaml

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/Extract.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Extraction

Generate OCaml from computation while erasing many proofs. Semantics still rely on extraction mappings and on the target runtime.

## Machine integers

Mapping nat to a machine int makes some operations faster but leaves an overflow and nonnegative-input boundary. State that boundary instead of assuming the mathematical theorem carries over unconditionally.

## Insertion sort

Give the extracted sorter a typed harness and test empty, duplicate, and descending sequences. A harness crash can originate at the translation boundary.

## Search tree

Wrap the extracted interface so callers only access operations covered by its invariants, not raw constructors that bypass ordering proofs.

## Measuring performance

Use identical distributions, compiler flags, and workloads and report all stages measured. A proof of correctness is not a prediction about latency.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
