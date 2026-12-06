# Cryptographic Constant-Time and Speculative Constant-Time

Independent study notes for [Software Foundations, Security Foundations v1.2](https://softwarefoundations.cis.upenn.edu/secf-current/SpecCT.html). Original headings follow the official topic order, grouping related subtopics. Coverage is defensive and conceptual; no exploit or attack reproduction material is included.

## Constant-time claim scope

Formal constant-time statements compare modeled observable traces for low-equivalent inputs. They are distinct from a promise of numerically identical wall-clock time on all machine configurations.

## Modeled operations and arrays

Define which expression and memory observations enter the model, and justify how abstract primitive behavior relates to platform guarantees. Branch equality by itself is insufficient when observations include other events.

## Static enforcement

A label-aware checker can reject uses outside the modeled constant-time discipline. A soundness argument connects accepted syntax to trace-equivalence semantics; conservatively rejected code might still satisfy the mathematical property.

## Noninterference theorem and practice

Prove expression lemmas and compose them over command derivations. Extend the model only with clearly classified operations; outside the model, consult maintained implementations and platform verification guidance.

## Speculative observation scope

A model that includes speculative activity represents more behaviors than ordinary architectural traces. A result proved for one observation model cannot simply be reused for a stronger one.

## Semantics and security definition

Formal speculative models specify admissible steps and observations. The proof obligation compares runs under the modeled scheduling assumptions without conflating speculative events with committed outputs.

## Mitigation verification

At a conceptual level, one approach relates an idealized safe semantics to the output of a verified transformation, then transfers a trace property. The equivalence relation and platform assumptions are essential parts of the argument; no procedural mitigation bypasses or reproduction steps are provided here.

## Interpreter and limitations

An executable interpreter can support model exploration only within its covered subset. Soundness relates its calculations to the formal semantics; empirical coverage is separate. The upstream listing marks its optional interpreter text as incomplete.

## Companion lab

[Run the Python/Rust models and check the Rocq theorem](../labs/sec/README.md). The example concerns separate public and private counters; it models public outputs only.
