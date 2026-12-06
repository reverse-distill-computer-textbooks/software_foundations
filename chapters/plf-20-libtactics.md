# General-Purpose Tactics

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/LibTactics.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Understand proof search's boundary

Tactics manipulate a goal state and synthesize proof terms. An untrusted tactic can time out or fail to produce a term; the kernel still checks a completed proof. But a library can make it easy to accidentally introduce axioms, leave goals admitted, or prove a statement different from what was intended. Audit assumptions independently of whether a command reports success.

**Worked case.** When an equality says `S n = 0`, constructor disjointness closes that case; `S n = S m` instead allows constructor injectivity to derive `n=m`. An inversion tactic often packages these operations. Inspect the resulting hypotheses before replacing a tailored inversion with broad automation.

**Check yourself.** Why isolate tactics used during development? A term accepted with an admission may rely on an extra axiom. Replace it with a proof, then inspect `Print Assumptions`. The lab compiles without admissions and prints assumptions for the fold and type-inference theorems.

[Run the companion lab](../labs/plf/README.md)
