From Stdlib Require Import List Arith.
Import ListNotations.

Fixpoint insert (x : nat) (xs : list nat) : list nat :=
  match xs with
  | [] => [x]
  | y :: ys => if Nat.leb x y then x :: xs else y :: insert x ys
  end.

Fixpoint isort (xs : list nat) : list nat :=
  match xs with
  | [] => []
  | x :: rest => insert x (isort rest)
  end.

Theorem insert_length : forall x xs, length (insert x xs) = S (length xs).
Proof.
  intros x xs; induction xs as [|y ys IH].
  - reflexivity.
  - simpl. destruct (Nat.leb x y).
    + reflexivity.
    + simpl. rewrite IH. reflexivity.
Qed.

Theorem sort_length : forall xs, length (isort xs) = length xs.
Proof.
  induction xs as [|x xs IH].
  - reflexivity.
  - simpl. rewrite insert_length, IH. reflexivity.
Qed.

Fixpoint ordered_from (prev : nat) (xs : list nat) : bool :=
  match xs with
  | [] => true
  | y :: rest => Nat.leb prev y && ordered_from y rest
  end.

Definition ordered (xs : list nat) : bool :=
  match xs with [] => true | x :: rest => ordered_from x rest end.

Definition contract (xs ys : list nat) : bool :=
  ordered ys &&
  forallb (fun k => Nat.eqb (count_occ Nat.eq_dec xs k) (count_occ Nat.eq_dec ys k))
          (xs ++ ys).

Fixpoint without_repeats (xs : list nat) : list nat :=
  match xs with
  | [] => []
  | x :: rest => x :: filter (fun y => negb (Nat.eqb x y)) (without_repeats rest)
  end.

Definition mutant (xs : list nat) : list nat := without_repeats (isort xs).

Fixpoint exact_lists (n : nat) : list (list nat) :=
  match n with
  | O => [[]]
  | S k => flat_map (fun x => map (cons x) (exact_lists k)) [0;1;2]
  end.

Definition corpus : list (list nat) := flat_map exact_lists (seq 0 5).

Example corpus_size : length corpus = 121.
Proof. vm_compute. reflexivity. Qed.

Example correct_on_corpus : forallb (fun xs => contract xs (isort xs)) corpus = true.
Proof. vm_compute. reflexivity. Qed.

Example weak_property_misses_mutant : forallb (fun xs => ordered (mutant xs)) corpus = true.
Proof. vm_compute. reflexivity. Qed.

Example first_mutant_witness :
  find (fun xs => negb (contract xs (mutant xs))) corpus = Some [0;0].
Proof. vm_compute. reflexivity. Qed.

Print Assumptions sort_length.
