From Stdlib Require Import Arith List Lia.

Fixpoint double_nat (n : nat) : nat :=
  match n with
  | O => O
  | S k => S (S (double_nat k))
  end.

Theorem double_nat_correct : forall n, double_nat n = n + n.
Proof.
  induction n as [| n IH].
  - reflexivity.
  - simpl. rewrite IH. lia.
Qed.

Theorem flip_twice : forall bits : list bool,
    map negb (map negb bits) = bits.
Proof.
  induction bits as [| b rest IH].
  - reflexivity.
  - simpl. rewrite IH. destruct b; reflexivity.
Qed.

Definition lookup_after_write (prior : nat -> option nat)
    (key value query : nat) : option nat :=
  if Nat.eqb query key then Some value else prior query.

Theorem lookup_same : forall prior key value,
    lookup_after_write prior key value key = Some value.
Proof. intros. unfold lookup_after_write. rewrite Nat.eqb_refl. reflexivity. Qed.

Theorem lookup_other : forall prior key value query,
    query <> key ->
    lookup_after_write prior key value query = prior query.
Proof.
  intros prior key value query H.
  unfold lookup_after_write. apply Nat.eqb_neq in H.
  rewrite H. reflexivity.
Qed.

Fixpoint evolve (fuel remaining count : nat) : option nat :=
  match fuel with
  | O => None
  | S f => match remaining with
           | O => Some count
           | S r => evolve f r (S count)
           end
  end.

Theorem evolve_sufficient : forall remaining count extra,
    evolve (S (remaining + extra)) remaining count = Some (remaining + count).
Proof.
  induction remaining as [| r IH].
  - intros count extra. reflexivity.
  - intros count extra.
    change (evolve (S (r + extra)) r (S count) = Some (S (r + count))).
    rewrite IH.
    f_equal. lia.
Qed.

Theorem evolve_too_little : forall remaining fuel count,
    fuel <= remaining -> evolve fuel remaining count = None.
Proof.
  intros remaining fuel. revert remaining.
  induction fuel as [| f IH].
  - intros remaining count H. reflexivity.
  - intros remaining count H.
    destruct remaining as [| r].
    + lia.
    + change (evolve f r (S count) = None). apply IH. lia.
Qed.

Print Assumptions double_nat_correct.
Print Assumptions flip_twice.
Print Assumptions lookup_same.
Print Assumptions lookup_other.
Print Assumptions evolve_sufficient.
Print Assumptions evolve_too_little.
