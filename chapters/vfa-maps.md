# Total and Partial Maps

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/Maps.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Total maps

Return a default for every unbound key. Update shadows exactly the compared key; a different key continues to use the previous function.

## Partial maps

Option-valued maps preserve the distinction between absence and any stored value. The write-at-same-key law and different-key preservation law make good abstract interface guarantees.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
