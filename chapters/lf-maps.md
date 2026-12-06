# Total and Partial Maps

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/Maps.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Library prerequisites

Use imports for equality tests and convenient notations, but keep semantic lemmas about lookup and update separate from library implementation details.

## Identifiers

Decide key equality independently of display syntax. A decidable comparison can be used for branching once related to mathematical identity.

## Total maps

A total map returns a value for every key, usually with a default. Functional update intercepts one key; distinct keys still use the old mapping.

## Partial maps

Model absence as None, making lookup conditions and shadowing explicit. These definitions are mathematical functions, not claims about production hash-table complexity.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
