From QuickChick Require Import QuickChick.

Inductive RetryStatus := Retrying | Recovered | Dropped.
Definition retryStatusGen : G RetryStatus := elements Retrying (Retrying :: Recovered :: Dropped :: nil).

Definition finished (r : RetryStatus) : bool :=
  match r with Retrying => false | _ => true end.

Definition classifier (r : RetryStatus) : bool :=
  match r with Recovered | Dropped => true | Retrying => false end.

Definition classifier_agrees (r : RetryStatus) : bool :=
  Bool.eqb (finished r) (classifier r).

Check retryStatusGen.
Example classifier_agrees_on_all_states :
  forall r, classifier_agrees r = true.
Proof. destruct r; reflexivity. Qed.
Print Assumptions classifier_agrees_on_all_states.
