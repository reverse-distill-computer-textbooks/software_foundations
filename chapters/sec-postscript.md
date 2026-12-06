# Postscript

Independent study notes for [Software Foundations, Security Foundations v1.2](https://softwarefoundations.cis.upenn.edu/secf-current/Postscript.html). Original headings follow the official topic order, grouping related subtopics. Coverage is defensive and conceptual; no exploit or attack reproduction material is included.

## Review

From output-only noninterference to trace- and termination-sensitive variants, each stronger guarantee changes what is compared. Re-audit the observer model before reusing a theorem.

## Research landscape

Parametricity, verified compilation, language-specific tools, and hardware isolation offer different trust boundaries. Identify whether the guarantee applies to source code, a compiler translation, a documented hardware model, or some combination.

## Next steps

Write the threat and observation model, identify authorized disclosure, and state assumptions explicitly. Add defensive regression checks and proofs alongside, rather than in place of, design review.

## Companion lab

[Run the Python/Rust models and check the Rocq theorem](../labs/sec/README.md). The example concerns separate public and private counters; it models public outputs only.
