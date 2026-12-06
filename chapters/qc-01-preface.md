# Preface: testing inside Rocq

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/qc-current/Preface.html) · [Version 2.1 release](https://softwarefoundations.cis.upenn.edu/qc-current/index.html)

## Set up two independent kinds of evidence
A specification can be a proposition for the kernel or a predicate that executable testing can decide on samples. Keep the statements aligned: a test that evaluates a different predicate is evidence for a different claim. The book's executable QuickChick commands need the plugin as well as Rocq; the companion finite enumeration needs only Rocq's standard library. Pin the toolchain and record the generator, size, limits, and seed when using randomized runs.

**Worked example.** To test that an insertion sort preserves multiplicities, implement an executable count comparison on finite lists. Separately prove the original algorithm preserves length; that proof is useful, but does not establish multiplicities. Track the stronger claim as open rather than calling the aggregate “verified.”

**Check yourself.** If `rocq compile` succeeds when the QuickChick plugin is absent, did the official examples run? No. A standalone file tests only its own definitions and commands.

[Run the finite property-checking lab](../labs/qc/README.md)
