# Software Foundations: Study Notes

Independent companion to the [official Software Foundations series](https://softwarefoundations.cis.upenn.edu/). This repository is in progress and currently includes the volumes indicated below.

- [Logical Foundations laboratory](labs/lf/README.md).
- [Programming Language Foundations laboratory](labs/plf/README.md).
- [Verified Functional Algorithms laboratory](labs/vfa/README.md).
- [QuickChick laboratory](labs/qc/README.md).
- Serve the repository with `python3 -m http.server 8000` and open [localhost:8000](http://localhost:8000/) for search and navigation.

## Volume coverage

| Volume | Guide status |
| --- | --- |
| Logical Foundations | Included (v7.1) |
| Programming Language Foundations | Included (v7.1) |
| Verified Functional Algorithms | Included (v2.1) |
| QuickChick | Included (v2.1) |
| Verifiable C | Not yet included |
| Separation Logic Foundations | Not yet included |
| Security Foundations | Not yet included |

Rocq proofs apply to the stated formal model, not to the separate Python or Rust programs. Follow each lab’s instructions for proof, test, and dependency boundaries.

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

### Verified Functional Algorithms

- [Preface](chapters/vfa-preface.md)
- [Basic Techniques for Comparisons and Permutations](chapters/vfa-perm.md)
- [Insertion Sort](chapters/vfa-sort.md)
- [Insertion Sort Verified With Multisets](chapters/vfa-multiset.md)
- [Insertion Sort With Bags](chapters/vfa-bagperm.md)
- [Selection Sort](chapters/vfa-selection.md)
- [Merge Sort, With Specification and Proof of Correctness](chapters/vfa-merge.md)
- [Total and Partial Maps](chapters/vfa-maps.md)
- [Binary Search Trees](chapters/vfa-searchtree.md)
- [Abstract Data Types](chapters/vfa-adt.md)
- [Running Coq Programs in OCaml](chapters/vfa-extract.md)
- [Red-Black Trees](chapters/vfa-redblack.md)
- [Number Representations and Efficient Lookup Tables](chapters/vfa-trie.md)
- [Priority Queues](chapters/vfa-priqueue.md)
- [Binomial Queues](chapters/vfa-binom.md)
- [Programming with Decision Procedures](chapters/vfa-decide.md)
- [Graph Coloring](chapters/vfa-color.md)

### QuickChick

- [Preface: testing inside Rocq](chapters/qc-01-preface.md)
- [Introduction: from properties to counterexamples](chapters/qc-02-introduction.md)
- [Typeclasses for test infrastructure](chapters/qc-03-typeclasses.md)
- [Core QuickChick: generation and shrinking](chapters/qc-04-qc.md)
- [Case study: a typed imperative language](chapters/qc-05-timp.md)
- [The QuickChick command-line workflow](chapters/qc-06-quickchicktool.md)
- [QuickChick reference: interfaces and contracts](chapters/qc-07-quickchickinterface.md)
- [Postscript: use testing and proving in sequence](chapters/qc-08-postscript.md)
- [Bibliography: reading bridges](chapters/qc-09-bib.md)

The [MIT license](LICENSE) applies to this repository’s original material only.
