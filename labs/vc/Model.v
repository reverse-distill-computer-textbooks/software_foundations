From Stdlib Require Import List.
Import ListNotations.

Fixpoint reverse_into (xs acc : list nat) : list nat :=
  match xs with
  | [] => acc
  | x :: tail => reverse_into tail (x :: acc)
  end.

Theorem reverse_into_correct : forall xs acc,
    reverse_into xs acc = rev xs ++ acc.
Proof.
  induction xs as [| x tail IH].
  - intros acc. reflexivity.
  - intros acc.
    change (reverse_into tail (x :: acc) = (rev tail ++ [x]) ++ acc).
    rewrite IH.
    change (rev tail ++ ([x] ++ acc) = (rev tail ++ [x]) ++ acc).
    first [apply app_assoc | symmetry; apply app_assoc].
Qed.

Theorem reverse_empty_acc : forall xs, reverse_into xs [] = rev xs.
Proof. intros xs. rewrite reverse_into_correct. apply app_nil_r. Qed.

Print Assumptions reverse_into_correct.
Print Assumptions reverse_empty_acc.
