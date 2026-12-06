(* Small proof of constant folding for arithmetic trees over natural numbers. *)
Inductive expr : Type :=
| Lit : nat -> expr
| Input : expr
| Plus : expr -> expr -> expr.

Fixpoint eval (x : nat) (e : expr) : nat :=
  match e with
  | Lit n => n
  | Input => x
  | Plus a b => eval x a + eval x b
  end.

Definition combine (a b : expr) : expr :=
  match a, b with
  | Lit m, Lit n => Lit (m + n)
  | _, _ => Plus a b
  end.

Fixpoint fold (e : expr) : expr :=
  match e with
  | Plus a b => combine (fold a) (fold b)
  | _ => e
  end.

Lemma combine_correct : forall x a b, eval x (combine a b) = eval x a + eval x b.
Proof. intros x a b; destruct a; destruct b; reflexivity. Qed.

Theorem fold_preserves_value : forall x e, eval x (fold e) = eval x e.
Proof.
  intros x e; induction e as [n | | a IHa b IHb].
  - reflexivity.
  - reflexivity.
  - simpl. rewrite combine_correct, IHa, IHb. reflexivity.
Qed.

Example leaves_input_residual :
  fold (Plus (Plus (Lit 1) (Lit 2)) Input) = Plus (Lit 3) Input.
Proof. reflexivity. Qed.

(* A tiny executable checker and declarative typing for the same fragment. *)
Inductive has_nat_type : expr -> Prop :=
| NatLit : forall n, has_nat_type (Lit n)
| NatInput : has_nat_type Input
| NatPlus : forall a b, has_nat_type a -> has_nat_type b -> has_nat_type (Plus a b).

Fixpoint checks_nat (e : expr) : bool :=
  match e with
  | Plus a b => if checks_nat a then checks_nat b else false
  | _ => true
  end.

Theorem checks_nat_sound : forall e, checks_nat e = true -> has_nat_type e.
Proof.
  induction e as [n | | a IHa b IHb]; simpl; intro H.
  - constructor.
  - constructor.
  - destruct (checks_nat a) eqn:E.
    + apply NatPlus.
      * apply IHa. reflexivity.
      * apply IHb. exact H.
    + discriminate H.
Qed.

Print Assumptions fold_preserves_value.
Print Assumptions checks_nat_sound.
