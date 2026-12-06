From Stdlib Require Import List Arith Sorting.Permutation.
Import ListNotations.

Fixpoint insert_nat (x : nat) (xs : list nat) : list nat :=
  match xs with
  | [] => [x]
  | h :: t => if Nat.leb x h then x :: h :: t else h :: insert_nat x t
  end.

Fixpoint sort_nat (xs : list nat) : list nat :=
  match xs with
  | [] => []
  | h :: t => insert_nat h (sort_nat t)
  end.

Theorem insert_nat_perm : forall x xs,
    Permutation (x :: xs) (insert_nat x xs).
Proof.
  intros x xs. induction xs as [| h t IH].
  - simpl. apply Permutation_refl.
  - simpl. destruct (Nat.leb x h).
    + apply Permutation_refl.
    + eapply perm_trans.
      * apply perm_swap.
      * apply perm_skip. exact IH.
Qed.

Theorem sort_nat_perm : forall xs, Permutation xs (sort_nat xs).
Proof.
  induction xs as [| h t IH].
  - simpl. apply perm_nil.
  - simpl. eapply perm_trans.
    + apply perm_skip. exact IH.
    + apply insert_nat_perm.
Qed.

Example sort_nat_example : sort_nat [2;0;2;1] = [0;1;2;2].
Proof. reflexivity. Qed.

Print Assumptions insert_nat_perm.
Print Assumptions sort_nat_perm.
