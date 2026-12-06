# Adding Records to STLC

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/Records.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Check labels, not just tuple positions

Records expose named fields. The calculus needs a grammar, a value rule, a lookup operation, and a projection step. The soundness proof relies on agreement between type-level lookup and value-level lookup. Unique labels are one way to keep lookup unambiguous; an alternative system that permits duplicates must specify which occurrence wins and use that rule consistently.

**Worked case.** If `r={count=7, valid=true}`, then `r.valid` has Bool and reduces to `true` once `r` is a record value. Projection `r.ready` has no matching field and must be rejected or given a specified dynamic error. Assuming field order has no meaning, permuting `count` and `valid` should not change what their names select; a compiler that lays out fields by position has to preserve that correspondence.

**Check yourself.** What must a canonical-forms lemma tell you beyond “the value is a record”? It should also guarantee that a statically requested label exists at runtime with a value of the statically assigned type.

[Run the companion lab](../labs/plf/README.md)
