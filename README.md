# Software Foundations: Study Notes

Independent companion to the [official Software Foundations series](https://softwarefoundations.cis.upenn.edu/). This is a work in progress: the current launch covers the two volumes listed below, not the complete seven-volume series.

- [Logical Foundations models and proof](labs/lf/README.md).
- [Programming Language Foundations models and proof](labs/plf/README.md).
- Serve the repository with `python3 -m http.server 8000` and open [localhost:8000](http://localhost:8000/) for full-text search and chapter navigation.

Start by predicting a result from the model assumptions. Then run both implementations and compare against the expected result. A bounded executable check is not a general proof.

## Contents


### Logical Foundations

- [Preface](chapters/lf-preface.md)
- [Functional Programming in Rocq](chapters/lf-basics.md)
- [Proof by Induction](chapters/lf-induction.md)
- [Working with Structured Data](chapters/lf-lists.md)
- [Polymorphism and Higher-Order Functions](chapters/lf-poly.md)
- [More Basic Tactics](chapters/lf-tactics.md)
- [Logic in Rocq](chapters/lf-logic.md)
- [Inductively Defined Propositions](chapters/lf-indprop.md)
- [Total and Partial Maps](chapters/lf-maps.md)
- [The Curry–Howard Correspondence](chapters/lf-proofobjects.md)
- [Induction Principles](chapters/lf-indprinciples.md)
- [A Formal Development of the Curry–Howard Correspondence](chapters/lf-curryhoward.md)
- [Properties of Relations](chapters/lf-rel.md)
- [Simple Imperative Programs](chapters/lf-imp.md)
- [Lexing and Parsing in Rocq](chapters/lf-impparser.md)
- [An Evaluation Function for Imp](chapters/lf-impcevalfun.md)
- [Extracting OCaml from Rocq](chapters/lf-extraction.md)
- [More Automation](chapters/lf-auto.md)
- [A Streamlined Treatment of Automation](chapters/lf-altauto.md)
- [Postscript](chapters/lf-postscript.md)
- [Bibliography](chapters/lf-bib.md)

### Programming Language Foundations

- [Preface](chapters/plf-01-preface.md)
- [Program Equivalence](chapters/plf-02-equiv.md)
- [Hoare Logic, Part I](chapters/plf-03-hoare.md)
- [Hoare Logic, Part II](chapters/plf-04-hoare2.md)
- [Hoare Logic as a Logic](chapters/plf-05-hoareaslogic.md)
- [Small-step Operational Semantics](chapters/plf-06-smallstep.md)
- [Type Systems](chapters/plf-07-types.md)
- [Simply Typed Lambda Calculus](chapters/plf-08-stlc.md)
- [Properties of STLC](chapters/plf-09-stlcprop.md)
- [Extensions to STLC](chapters/plf-10-morestlc.md)
- [Subtyping](chapters/plf-11-sub.md)
- [A Typechecker for STLC](chapters/plf-12-typechecking.md)
- [Adding Records to STLC](chapters/plf-13-records.md)
- [Typing Mutable References](chapters/plf-14-references.md)
- [Subtyping with Records](chapters/plf-15-recordsub.md)
- [Normalization of STLC](chapters/plf-16-norm.md)
- [Partial Evaluation](chapters/plf-17-pe.md)
- [Postscript](chapters/plf-18-postscript.md)
- [Bibliography and reading paths](chapters/plf-19-bib.md)
- [General-Purpose Tactics](chapters/plf-20-libtactics.md)
- [Using the Rocq Tactic Library](chapters/plf-21-usetactics.md)
- [Proof Automation](chapters/plf-22-useauto.md)

The [MIT license](LICENSE) applies to this repository’s original notes and examples only. Original textbook materials retain their own terms.

## Volume coverage

| Volume | Guide status |
| --- | --- |
| 1. Logical Foundations (v7.1) | Included |
| 2. Programming Language Foundations (v7.1) | Included |
| 3. Verified Functional Algorithms | Not yet included |
| 4. QuickChick | Not yet included |
| 5. Verifiable C | Not yet included |
| 6. Separation Logic Foundations | Not yet included |
| 7. Security Foundations | Not yet included |

Rocq compiles the claims in the provided proof files. It does not certify the separately implemented Python and Rust programs. The companion suites were run with Rocq 9.2 and a stable Rust toolchain.
