/- A stand-in for the few Mathlib names used in the reproduction. -/
def Finset (α : Type) := List α
class Fintype (α : Type) where elems : Finset α
def Finset.univ {α : Type} [Fintype α] : Finset α := Fintype.elems
def Finset.sum {α : Type} (s : Finset α) (f : α → Nat) : Nat := List.foldr (fun a t => f a + t) 0 s
def Finset.card {α : Type} (s : Finset α) : Nat := List.length s
structure Units (n : Nat) where val : Fin n
instance (n : Nat) : Fintype (Units n) := ⟨([] : List (Units n))⟩
