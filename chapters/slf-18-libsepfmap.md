# Appendix: finite maps

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/slf-current/LibSepFmap.html) · [Version 3.1 release](https://softwarefoundations.cis.upenn.edu/slf-current/index.html)

## Prove algebraic facts where they belong

A finite-map interface needs operations such as lookup, domain, singleton, and disjoint union. Representations may differ in order, balance, or function encoding. If a theorem cares only about lookups, prove observational equality instead of equating internal representations. Establish disjointness explicitly before using commutative union laws.

## Worked example

Let h map 7 to 3 and f map 12 to 8. Their union has defined values at 7 and 12. If both contain 7, a left-biased implementation picks h's value, but that behavior is not the intended meaning of separation; the lab boundary rejects overlap before composition.

## Check yourself

Why isn't arbitrary left-biased union commutative? At an overlapping key two operands can hold different values; exchanging them changes which wins.

[Run the local-ownership lab](../labs/slf/README.md)
