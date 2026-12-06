From Stdlib Require Import List.

Inductive op : Type :=
  | AddPublic : nat -> op
  | AddPrivate : nat -> op.

Fixpoint run (prog : list op) (pub priv : nat) : nat * nat :=
  match prog with
  | nil => (pub, priv)
  | cons (AddPublic n) rest => run rest (pub + n) priv
  | cons (AddPrivate n) rest => run rest pub (priv + n)
  end.

Theorem public_noninterference : forall prog pub priv1 priv2,
    fst (run prog pub priv1) = fst (run prog pub priv2).
Proof.
  induction prog as [| action rest IH].
  - intros pub priv1 priv2. reflexivity.
  - intros pub priv1 priv2. destruct action; simpl; apply IH.
Qed.

Print Assumptions public_noninterference.
