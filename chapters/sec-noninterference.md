# Defining Secrecy and Secure Multi-Execution

Independent study notes for [Software Foundations, Security Foundations v1.2](https://softwarefoundations.cis.upenn.edu/secf-current/Noninterference.html). Original headings follow the official topic order, grouping related subtopics. Coverage is defensive and conceptual; no exploit or attack reproduction material is included.

## Why one execution is insufficient

A single public result does not establish whether changing confidential inputs would have changed that result. A relational property compares two executions whose public inputs agree.

## Pure-function noninterference

Write the model as f(public,private) = (public_result,private_result). Require equality of public results for every pair sharing a public argument, while private results may differ.

## An excessively strong policy

Demanding equality of the whole result would incorrectly prohibit lawful private processing. Select an observation projection appropriate to the authorized consumer.

## Splitting views

If a deterministic public projection is constant across private inputs for every public argument, factor it through the public input when a representative private input is available. This explains the connection between a relational condition and separated computation.

## Secure multi-execution

Run distinct views with distinct permitted observations, and ensure the public view receives a fixed allowed replacement for confidential input. Track scheduling and interaction semantics separately; the basic idea alone is not a universal guarantee.

## State transformers

Define low-equivalence as equality of public state. A safe transformer maps low-equivalent initial states to low-equivalent final states under the stated assumptions.

## Stateful multi-execution

Route observations by level and preserve state invariants between steps. Equality on final low stores is one claim; equality of all emitted events is stronger.

## Loop-free imperative programs

Use syntax and semantics to prove expression and command lemmas. The simplicity of termination in the loop-free fragment should be stated explicitly.

## Maintaining views in imperative programs

Establish equivalence under the supported subset and preserve the projection at command boundaries. Treat output routing as part of the trusted model rather than assuming all host effects are mediated.

## Loops and termination

One execution might terminate when another does not. Distinguish the conditional claim that terminating executions agree from the stronger requirement that their termination behavior also agrees.

## Multi-execution with loops

A scheduling choice can influence which results become available. A final-store proof does not decide when an observer receives an event.

## Termination-sensitive secrecy

Require appropriate agreement on both observable termination and public results. This companion gives the distinction, not a recipe for demonstrating leakage against software.

## Companion lab

[Run the Python/Rust models and check the Rocq theorem](../labs/sec/README.md). The example concerns separate public and private counters; it models public outputs only.
