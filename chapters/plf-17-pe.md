# Partial Evaluation

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/PE.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Keep residual work and state consistent

Constant folding uses literal subexpressions; partial evaluation also propagates known inputs so that more work becomes static. A partial state distinguishes “known to equal v” from “unknown,” which is not the same as a known zero. At an unresolved branch, keep only information compatible with all residual paths or represent the path split explicitly. Loops and control-flow specialization need a termination strategy, such as finite abstractions, memoized variants or conservative fallback.

**Worked case.** With static `offset=10`, specialize `if fast then offset+2 else offset+n` into `if fast then 12 else 10+n`. Preserve values for every dynamic assignment to `fast,n` consistent with `offset=10`; the claim need not hold if the original program receives offset 11. The lab specializes pure expressions from a typed environment; it neither unrolls loops nor simulates unknown stores.

**Check yourself.** Is replacing an unknown variable with zero a safe approximation? No. `x+1` becomes 1 and fails at `x=2`. Preserve a residual reference to unknown inputs or prove that they cannot change the result.

[Run the companion lab](../labs/plf/README.md)
