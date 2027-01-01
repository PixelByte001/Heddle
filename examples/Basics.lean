/-! A small file covering the points where a careless translation would say something false. -/

theorem and_swap (p q : Prop) (h : p ∧ q) : q ∧ p := ⟨h.2, h.1⟩

theorem sub_truncates : (2 : Nat) - 5 = 0 := rfl

opaque secret : Nat

axiom Point : Type

axiom origin : Point

theorem uses_sorry (n : Nat) : n < n := sorry

private theorem hidden (n : Nat) : 0 + n = n := Nat.zero_add n

theorem uses_hidden (n : Nat) : 0 + (0 + n) = n := by rw [hidden, hidden]

def half : Nat → Nat
  | 0 => 0
  | 1 => 0
  | n+2 => half n + 1

theorem fin_wraps : (2 : Fin 3) + 2 = 1 := rfl

structure Pt where
  x : Int
  y : Int

inductive Tree where
  | leaf
  | node (l : Tree) (value : Nat) (r : Tree)

def Tree.mirror : Tree → Tree
  | .leaf => .leaf
  | .node l v r => .node r.mirror v l.mirror

theorem Tree.mirror_mirror (t : Tree) : t.mirror.mirror = t := by
  induction t with
  | leaf => rfl
  | node l v r ihl ihr => simp [Tree.mirror, ihl, ihr]
