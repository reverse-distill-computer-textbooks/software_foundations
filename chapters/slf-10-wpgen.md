# Weakest Precondition Generator

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/WPgen.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Push result assertions backward through syntax

A generator composes formula transformers rather than searching for all execution derivations. The value case applies the result assertion directly. The sequence or let case feeds its body's transformer to the first command, with the bound value available. Higher-order continuations allow a formula to refer to future results as functions.

## Worked example

To prove `write a 9; read a` returns 9 and preserves `a↦9`, start from that final assertion. The last read must begin with `a↦9`; preceding it with the write only needs any owned previous contents of a. The lab isolates the write rule with disjoint ownership.

## Check yourself

Why avoid duplicating an unknown guard in multiple obligations? Bind the evaluated guard once; evaluating it twice can repeat effects and no longer represent the semantics.

[Run the local-ownership lab](../labs/slf/README.md)
