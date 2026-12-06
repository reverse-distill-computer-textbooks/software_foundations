From Stdlib Require Import Arith.

(* Observation model only. This is not the full course heap semantics. *)
Definition heap := nat -> option nat.
Definition merge (left right : heap) : heap :=
  fun i => match left i with Some x => Some x | None => right i end.
Definition write (h : heap) (i v : nat) : heap :=
  fun j => if Nat.eq_dec i j then Some v else h j.
Definition disjoint (left right : heap) : Prop :=
  forall i x y, left i = Some x -> right i = Some y -> False.

Lemma write_at : forall h i v, write h i v i = Some v.
Proof.
  intros. unfold write. destruct (Nat.eq_dec i i); [reflexivity|contradiction].
Qed.

Lemma write_elsewhere : forall h i j v, i <> j -> write h i v j = h j.
Proof.
  intros h i j v H. unfold write. destruct (Nat.eq_dec i j); [contradiction|reflexivity].
Qed.

Theorem write_merge_local : forall owned frame i j v,
  write (merge owned frame) i v j = merge (write owned i v) frame j.
Proof.
  intros owned frame i j v. destruct (Nat.eq_dec i j) as [E|N].
  - subst j. rewrite write_at. unfold merge. rewrite write_at. reflexivity.
  - rewrite (write_elsewhere (merge owned frame) i j v N).
    unfold merge. rewrite (write_elsewhere owned i j v N). reflexivity.
Qed.

Theorem write_keeps_disjoint : forall owned frame i previous v,
  owned i = Some previous ->
  disjoint owned frame ->
  disjoint (write owned i v) frame.
Proof.
  intros owned frame i previous v Howned Hsep j x y Hwrite Hframe.
  destruct (Nat.eq_dec i j) as [E|N].
  - subst j. exact (Hsep i previous y Howned Hframe).
  - rewrite (write_elsewhere owned i j v N) in Hwrite.
    exact (Hsep j x y Hwrite Hframe).
Qed.

Theorem framed_read_unchanged : forall owned frame i previous v j y,
  owned i = Some previous ->
  disjoint owned frame ->
  frame j = Some y ->
  merge (write owned i v) frame j = Some y.
Proof.
  intros owned frame i previous v j y Howned Hsep Hframe.
  pose proof (write_keeps_disjoint owned frame i previous v Howned Hsep) as D.
  unfold merge. destruct (write owned i v j) as [x|] eqn:Hx.
  - exfalso. exact (D j x y Hx Hframe).
  - exact Hframe.
Qed.

Print Assumptions write_merge_local.
Print Assumptions framed_read_unchanged.
