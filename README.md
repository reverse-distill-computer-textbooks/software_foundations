# Software Foundations: Study Notes

Independent companion to the [official Software Foundations series](https://softwarefoundations.cis.upenn.edu/). The volumes currently included are listed below.

- [Logical Foundations laboratory](labs/lf/README.md).
- [Programming Language Foundations laboratory](labs/plf/README.md).
- [Verified Functional Algorithms laboratory](labs/vfa/README.md).
- [QuickChick laboratory](labs/qc/README.md).
- [Verifiable C laboratory](labs/vc/README.md).
- [Separation Logic Foundations laboratory](labs/slf/README.md).
- [Security Foundations laboratory](labs/sec/README.md).
- Serve the root with `python3 -m http.server 8000` and open [localhost:8000](http://localhost:8000/) for search and navigation.

## Volume coverage

| Volume | Guide status |
| --- | --- |
| Logical Foundations | Included (v7.1) |
| Programming Language Foundations | Included (v7.1) |
| Verified Functional Algorithms | Included (v2.1) |
| QuickChick | Included (v2.1) |
| Verifiable C | Included (v2.1) |
| Separation Logic Foundations | Included (v3.1) |
| Security Foundations | Included (v1.2) |

Rocq proofs apply to the formal model, not the separate Python/Rust implementations. The Verifiable C toy proof does not certify a C binary with VST or CompCert. Security Foundations covers models and mitigations without exploit reproduction or operational attack details.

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

### Verifiable C

- [Preface](chapters/vc-preface.md)
- [Introduction to Verifiable C](chapters/vc-verif-sumarray.md)
- [Linked Lists in Verifiable C](chapters/vc-verif-reverse.md)
- [Stack ADT Implemented by Linked Lists](chapters/vc-verif-stack.md)
- [A Client of the Stack Functions](chapters/vc-verif-triang.md)
- [List Segments](chapters/vc-verif-append1.md)
- [Magic Wand and Partial Data Structures](chapters/vc-verif-append2.md)
- [String Functions](chapters/vc-verif-strlib.md)
- [Functional Model of Hash Tables](chapters/vc-hashfun.md)
- [Correctness Proof of hash.c](chapters/vc-verif-hash.md)
- [Introduction to Verified Software Units](chapters/vc-vsu-intro.md)
- [VSU Specification of the Stack Module](chapters/vc-spec-stack.md)
- [VSU Specification of the Triang Module](chapters/vc-spec-triang.md)
- [Specification of External malloc, free, exit Functions](chapters/vc-spec-stdlib.md)
- [VSU Verification of the Stack Module](chapters/vc-vsu-stack.md)
- [VSU Verification of the Triang Module](chapters/vc-vsu-triang.md)
- [Axiomatization of malloc/free/exit](chapters/vc-vsu-stdlib.md)
- [Linking the Verified Units with Main](chapters/vc-vsu-main.md)
- [Malloc/free/exit Programmed in C](chapters/vc-vsu-stdlib2.md)
- [Linking with the Implemented Allocator](chapters/vc-vsu-main2.md)
- [Postscript and Bibliography](chapters/vc-postscript.md)
- [Bibliography](chapters/vc-bib.md)

### Separation Logic Foundations

- [Introduction to the Course](chapters/slf-01-preface.md)
- [Basic Proofs in Separation Logic](chapters/slf-02-basic.md)
- [Representation Predicates](chapters/slf-03-repr.md)
- [Heap Predicates](chapters/slf-04-hprop.md)
- [Heap Entailment](chapters/slf-05-himpl.md)
- [Structural Reasoning Rules](chapters/slf-06-triples.md)
- [Reasoning Rules for Term Constructs](chapters/slf-07-rules.md)
- [The Magic Wand and Other Operators](chapters/slf-08-wand.md)
- [Semantics of Weakest Preconditions](chapters/slf-09-wpsem.md)
- [Weakest Precondition Generator](chapters/slf-10-wpgen.md)
- [Soundness of the WP Generator](chapters/slf-11-wpsound.md)
- [Affine Separation Logic](chapters/slf-12-affine.md)
- [Reasoning about Arrays](chapters/slf-13-arrays.md)
- [Reasoning about Records](chapters/slf-14-records.md)
- [Conclusion and Perspectives](chapters/slf-15-postscript.md)
- [Bibliography and reading paths](chapters/slf-16-bib.md)
- [Appendix: the full construction](chapters/slf-17-libsepreference.md)
- [Appendix: finite maps](chapters/slf-18-libsepfmap.md)
- [Appendix: program variables](chapters/slf-19-libsepvar.md)
- [Appendix: simplifying entailments](chapters/slf-20-libsepsimpl.md)
- [Appendix: minimal soundness construction](chapters/slf-21-libsepminimal.md)

### Security Foundations

- [Preface](chapters/sec-preface.md)
- [Defining Secrecy and Secure Multi-Execution](chapters/sec-noninterference.md)
- [Information-Flow-Control Type Systems](chapters/sec-staticifc.md)
- [Cryptographic Constant-Time and Speculative Constant-Time](chapters/sec-specct.md)
- [Postscript](chapters/sec-postscript.md)
- [Bibliography](chapters/sec-bib.md)

The [MIT license](LICENSE) applies to this repository’s original material only.
