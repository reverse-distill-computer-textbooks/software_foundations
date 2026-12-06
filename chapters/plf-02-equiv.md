# Program Equivalence

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/Equiv.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Choose an observation before claiming equivalence

For a deterministic imperative language one useful comparison says that the programs admit exactly the same initial-to-final-state evaluation pairs. This treats divergence symmetrically but does not count execution time. Expression equivalence instead compares evaluated values in every state. Lifting either relation through constructs requires a congruence lemma. For a loop, prove matching iterations by induction on a terminating evaluation derivation; don't assume the loop terminates just to derive equivalence.

**Worked case.** Consider the pure arithmetic tree `(1+2)+x`. Fold the closed subtree into `3`; the variable must stay residual, since `x=0` gives 3 and `x=4` gives 7. In the lab, closed booleans also select an `if` branch. The optimizer is verified against evaluation **only for the Rocq natural-addition fragment**; the full dynamic language has additional type errors, and an aggressive rule could erase a selected error.

**Check yourself.** Two nondeterministic programs both sometimes return 0, but only one can return 1. Are they equivalent for may-termination observations that include the result? No. Also specify whether divergence itself is observable or only successful outcomes are compared.

[Run the companion lab](../labs/plf/README.md)
