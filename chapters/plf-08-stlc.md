# Simply Typed Lambda Calculus

[Upstream chapter](https://softwarefoundations.cis.upenn.edu/plf-current/Stlc.html) · [Version 7.1 release](https://softwarefoundations.cis.upenn.edu/plf-current/index.html)

## Substitute without capturing a free variable

The core language has variables, function abstractions and application; its fundamental type constructor is the arrow. This chapter also has booleans and conditionals. A context records types of free variables; extending it under a binder shadows an older binding. Evaluation of an application needs a function value and, under call by value, a value argument before beta reduction.

**Worked case.** Consider `(λx:Bool. λy:Bool. x) true`. The outer type is `Bool → (Bool → Bool)`; replacing the free occurrences of `x` in its body yields `λy:Bool. true`. For an open illustrative substitution, replacing `x` with free `y` in `λy. x` needs renaming, e.g. `λfresh. y`. Otherwise the result incorrectly binds the argument's free variable. Some formalizations side-step full capture-avoiding machinery only by restricting the substitution theorem to a closed substituent.

**Check yourself.** Why doesn't `λx. x x` type in the simply typed calculus? The same parameter would need both a type `T` and arrow type `T → U`, requiring an infinite recursive type not present in this system.

[Run the companion lab](../labs/plf/README.md)
