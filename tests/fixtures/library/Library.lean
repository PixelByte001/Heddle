import Stub
/- Source of `library.ndjson`: `Repro` of issue #1, with `Stub` standing in for Mathlib. -/

def unitSum (p : Nat) (f : Fin p → Nat) : Nat := Finset.sum Finset.univ (fun u : Units p => f u.val)

def unitCount (p : Nat) : Nat := Finset.card (Finset.univ : Finset (Units p))

def half (q : Nat) [NeZero q] (n : Nat) : Nat := n / 2

def shift (q : Nat) [NeZero q] : Nat → Nat
  | 0 => q
  | n + 1 => shift q n + 1

def pick (q : Nat) [NeZero q] : Nat :=
  match q with
  | 0 => 0
  | n + 1 => n

def double {α : Type} [Add α] (x : α) : α := x + x

theorem half_zero (q : Nat) [NeZero q] : half q 0 = 0 := by simp [half]

theorem ne (q : Nat) [h : NeZero q] : q ≠ 0 := h.out
