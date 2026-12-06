# Proof Automation

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/UseAuto.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Pick a decision procedure that fits the goal

Heuristic search combines premises and hints within a bound; it is not required to find every theorem. A decision procedure handles a specific syntactic and semantic theory. Linear integer or natural-number arithmetic, polynomial identities, and equality plus uninterpreted functions support different procedures. Keep inventories of the proof's assumptions and why a solver is appropriate.

**Worked case.** Show `2*x+y = 2*(x-1)+(y+2)` over integers by linear arithmetic (or ring normalization after unfolding subtraction); no property of a program syntax tree is required. Over naturals, subtraction truncates, and at zero the statement is false. Supply a positivity hypothesis before using the identity for an invariant.

**Check yourself.** Why can a validated proof break when one adds an apparently helpful global hint? The exact search path, depth, and order can change and stop before discovering a proof. Keep important proof structure explicit and bound the intended search.

[Run the companion lab](../labs/plf/README.md)
