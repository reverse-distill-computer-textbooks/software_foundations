# Postscript: use testing and proving in sequence

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/qc-current/Postscript.html) · [Version 2.1 release](https://softwarefoundations.cis.upenn.edu/qc-current/index.html)

## Move from an experiment to an argument
Use early property tests to debug specifications, generators, and algorithms, then prove an essential subset of the established contract. Keep difficult nonfunctional and integration requirements visible rather than replacing them silently with a simpler theorem. A formal theorem can tell you the generator never generates an ill-typed expression; an empirical run can tell you most samples are still trivial literals.

**Worked example.** The companion enumerates 121 cases and proves that one insertion adds exactly one element for any list. These statements complement each other: bounded tests can exercise sortedness and multiplicity; proving insertion length does not certify the entire sorting algorithm.

**Check yourself.** Which attachment would make a failure easier to diagnose? Keep minimized input, seed (if random), generator parameters, and which observation failed. An unlabelled failed-test count is not enough.

[Run the finite property-checking lab](../labs/qc/README.md)
