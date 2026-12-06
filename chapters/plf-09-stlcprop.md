# Properties of STLC

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/StlcProp.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## See how substitution connects syntax to evaluation

Canonical forms establish, for example, that a closed arrow-typed value is an abstraction. In the progress proof for application, either the function steps, the value function's argument steps, or both are values and the function's canonical form enables beta reduction. Preservation of beta reduction uses a substitution lemma: a derivation in a context containing `x:T`, plus an appropriately typed argument, yields a derivation after replacing `x`.

**Worked case.** Starting with `(λx:Bool. if x then false else true) true`, context `x:Bool` types the body as Bool. After replacing `x` with `true`, the conditional remains Bool; the next step yields `false`. Weakening justifies carrying a derivation into a larger context that agrees on its relevant assignments.

**Check yourself.** For a proof by induction on typing, what must stay generalized before applying the induction hypothesis in the abstraction case? The ambient context and appropriate replacement information must be flexible enough to apply the hypothesis under the extended binder. Account explicitly for shadowing and freshness.

[Run the companion lab](../labs/plf/README.md)
