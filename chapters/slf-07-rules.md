# Reasoning Rules for Term Constructs

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/Rules.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Read the rule that matches the next syntax

A value returns without changing resources. A let-binding evaluates its bound term first, then uses its postcondition instantiated at the yielded value to establish the body's precondition. Conditionals pick a branch based on the guard. Function calls use the body through a specification, with substitution or closure environments respecting the binding conventions.

## Worked example

For `let old = read a in write a (old+1)`, the read establishes `a↦n` together with `old=n`. The continuation consumes `a↦n` and establishes `a↦n+1`; unrelated `b↦m` can remain framed throughout.

## Check yourself

What does it mean to substitute the returned value into the postcondition for the continuation? The resource assertion can depend on that value. Use the runtime result, not an arbitrary symbolic constant disconnected from the read.

[Run the local-ownership lab](../labs/slf/README.md)
