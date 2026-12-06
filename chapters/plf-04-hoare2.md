# Hoare Logic, Part II

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/Hoare2.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Pick an invariant with a useful exit story

A decorated program records cutpoints and assertions, and a verification-condition generator reduces a whole triple to a family of local implications. For a while loop, show establishment, preservation under invariant plus guard, and the desired result under invariant plus guard-false. Those obligations are about the actual initialization and loop update, not about every mathematically equivalent-looking formula. A decreasing natural-valued variant is a different argument and is needed for total correctness.

**Worked case.** Starting with `a=N,b=0`, while `a>0` decrement `a` and add 2 to `b`. Preserve `2a+b=2N` since losing 2 on one side adds 2 back from `b`. At exit `a=0`, so `b=2N`; `a` is also the terminating variant. Test the edge case `N=0` because it never takes the loop body.

**Check yourself.** Is `a>=0` a good invariant? It may be inductive but is insufficient for the stated result. An invariant both survives iterations and constrains the state enough at exit.

[Run the companion lab](../labs/plf/README.md)
