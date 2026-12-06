# Working with Structured Data

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/Lists.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Numeric pairs

Product constructors preserve two independent fields; case-split before expecting a pairing expression to simplify. Destructing a pair and rebuilding it gives the same pair.

## Numeric lists

A list is empty or a head with a tail. Append recurses on one operand; therefore one identity law may simplify directly while the other needs induction.

## Reasoning about lists

Use a theorem prover’s search to discover lemmas, but pin the exact theorem used. Structural induction on a list typically follows the append or fold definition.

## Options

A missing element is None, not an arbitrary valid value such as zero. Pattern-match to handle an empty list exactly once at the function boundary.

## Partial maps

A lookup returns an option. Adding a binding supersedes a previous binding at that key while preserving observations at distinct keys.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
