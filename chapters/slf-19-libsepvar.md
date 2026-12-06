# Appendix: program variables

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/LibSepVar.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Separate identifiers and addresses

A variable environment maps identifiers to values. A value may happen to be a heap location, but renaming a bound variable does not rename the referenced location. Substitution must respect binding and avoid capture, while the semantics may represent bindings using environments instead of explicit substitution.

## Worked example

With `let r = a in write r 9`, the logical identifier r is bound to address a. Renaming r to a fresh symbol changes neither the address nor its ownership. By contrast, reallocating a to a different address can require a representation invariant or a different observational claim.

## Check yourself

If two variable names differ, do their referenced resources separate? Not necessarily. Two identifiers can hold the same location.

[Run the local-ownership lab](../labs/slf/README.md)
