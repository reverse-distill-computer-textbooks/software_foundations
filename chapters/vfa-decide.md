# Programming with Decision Procedures

Independent notes for [Software Foundations, Verified Functional Algorithms v2.1](https://softwarefoundations.cis.upenn.edu/vfa-current/Decide.html). The official volume provides the full formal developments and exercises; the headings below paraphrase its topics in order.

## Reflection

A reflect predicate packages a Boolean test with evidence connecting true and false branches to the property and its negation. This makes a program's conditional reusable in proofs.

## Informative sum

A sumbool value selects a proof of P or of not P, exposing the choice as data where appropriate. Use library decidability lemmas rather than postulating a branch.

## Computability

A theorem P∨¬P alone need not provide executable decision data. Use a terminating algorithm with proof of the selected branch when computation matters.

## Opacity

Qed closes a theorem but hides its body from ordinary unfolding. A computational decision definition may need transparency via Defined so it reduces in tests or proofs.

## Trade-off

Use Boolean tests for clean extraction and conventional APIs; use proof-carrying decisions when the branch needs direct dependent evidence. Prove an explicit correspondence if offering both.

## Companion lab

[Compare the Python, Rust, and Rocq models](../labs/vfa/README.md). The lab complements the notes; it does not reproduce all of the volume's formal developments.
