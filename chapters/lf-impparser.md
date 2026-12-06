# Lexing and Parsing in Rocq

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/ImpParser.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Internals

A lexer groups characters into tokens; a parser consumes tokens to construct an AST. Explicitly model leftover input and failure; fuel can bound a recursive parser without certifying completeness for every bound.

## Examples

Contrast a valid assignment with malformed input, unbalanced brackets, and valid prefixes followed by junk. Parsing success says nothing about evaluation or termination.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
