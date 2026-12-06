# Functional Programming in Rocq

Independent study notes for [Software Foundations, Volume 1: Logical Foundations v7.1](https://softwarefoundations.cis.upenn.edu/lf-current/Basics.html). Follow the upstream chapter for exact definitions and problem sets; this companion reorganizes explanations in the chapter's topic order and uses original examples.

## Introduction

Work from data constructors to total functions and then prove small equations about evaluation.

## Data and functions

Enumerations give finite alternatives, tuples group fields, and natural numbers have zero/successor constructors. Pattern matching must cover all constructors. Modules bound names; types specify which inputs and outputs are sensible.

## Simplification

A definitional equality closes by reflexivity after reduction, such as a match on a known Boolean. A variable can block the match rather than choosing a branch.

## Rewriting

Use an equality to replace one side by the other at a matching position. Look at local assumptions when simplification alone stops.

## Case analysis

Destruct an enumeration to prove each alternatives separately. Unlike induction, this introduces no induction hypothesis. Structural recursion requires a visibly smaller argument.

## Practice and checking

Convert between small binary representations numerically, including zero and carries. Run examples for boundary cases, then formulate the property that covers all cases.

## Companion lab

The [matching Python, Rust, and Rocq lab](../labs/lf/README.md) separates executable assertions from checked proofs and shows where the models are deliberately smaller than the upstream development.
