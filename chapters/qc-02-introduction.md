# Introduction: from properties to counterexamples

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/qc-current/Introduction.html) · [Version 2.1 release](https://softwarefoundations.cis.upenn.edu/qc-current/index.html)

## Test the intended contract
An example-based test picks the input first. Property testing specifies what must hold and lets a generator select inputs. A good sorting spec asks for sorted output and that each input value appears with the same multiplicity in the output. Sortedness alone accepts a function returning the empty list. Input/output list equality, on the other hand, rejects correct reordering.

## Turn a failure into a small witness
Test `sort [2,1,2]` against sortedness and multiplicity. A candidate result `[1,2]` passes the former and fails the latter, at value 2. A useful shrinker drops the unrelated 1, so `[2,2]` still fails. A single reproducible witness refutes a universal proposition. A million successful randomized tests do not prove it.

**Check yourself.** Is idempotence sufficient to certify sorting? No: constant-empty output and sorted unique output can both be idempotent.

[Run the finite property-checking lab](../labs/qc/README.md)
