/-! Every kind of declaration and term the Lean language can produce. -/
universe u v

axiom Point : Type
axiom origin : Point
axiom choose_one : ∀ p : Point, p = origin

theorem uses_axiom (p q : Point) : p = q := (choose_one p).trans (choose_one q).symm

theorem uses_sorry (n : Nat) : n < n := sorry

theorem by_decide : ∀ n < 5, n * n < 25 := by decide

def half : Nat → Nat
  | 0 => 0
  | 1 => 0
  | n+2 => half n + 1

mutual
def isEven : Nat → Bool
  | 0 => true
  | n+1 => isOdd n
def isOdd : Nat → Bool
  | 0 => false
  | n+1 => isEven n
end

theorem even_two : isEven 2 = true := rfl

mutual
inductive Even : Nat → Prop
  | zero : Even 0
  | succ : ∀ n, Odd n → Even (n+1)
inductive Odd : Nat → Prop
  | succ : ∀ n, Even n → Odd (n+1)
end

theorem odd_one : Odd 1 := Odd.succ 0 Even.zero

inductive Rose (α : Type u) where
  | node : α → List (Rose α) → Rose α

def Rose.size {α : Type u} : Rose α → Nat
  | .node _ cs => 1 + (cs.attach.map (fun c => c.1.size)).sum
decreasing_by have := List.sizeOf_lt_of_mem c.2; simp; omega

def gcd' (a b : Nat) : Nat :=
  if h : b = 0 then a else gcd' b (a % b)
termination_by b
decreasing_by exact Nat.mod_lt _ (Nat.pos_of_ne_zero h)

def ack : Nat → Nat → Nat
  | 0, n => n+1
  | m+1, 0 => ack m 1
  | m+1, n+1 => ack m (ack (m+1) n)
termination_by m n => (m, n)

partial def loop (n : Nat) : Nat := loop (n+1)

opaque secret : Nat

def parity (n : Nat) : String := match n % 2 with | 0 => "even" | _ => "odd"

structure Pt where
  x : Int
  y : Int
deriving DecidableEq

def Pt.add (p q : Pt) : Pt := ⟨p.x + q.x, p.y + q.y⟩

instance : Add Pt := ⟨Pt.add⟩

theorem Pt.add_comm (p q : Pt) : p + q = q + p := by
  show Pt.add p q = Pt.add q p
  simp [Pt.add, Int.add_comm]

class Magma (α : Type u) where
  op : α → α → α

class CommMagma (α : Type u) extends Magma α where
  comm : ∀ a b : α, op a b = op b a

open Magma in
theorem op_comm4 {α} [CommMagma α] (a b c d : α) : op (op a b) (op c d) = op (op d c) (op b a) := by
  rw [CommMagma.comm (op a b), CommMagma.comm c d, CommMagma.comm a b]

def Parity : Setoid Nat := ⟨fun a b => a % 2 = b % 2, ⟨fun _ => rfl, Eq.symm, Eq.trans⟩⟩

def Z2 := Quotient Parity

def Z2.flip : Z2 → Z2 :=
  Quotient.lift (fun n => Quotient.mk Parity (n+1)) (fun a b (h : a % 2 = b % 2) => Quotient.sound (s := Parity) (show (a+1) % 2 = (b+1) % 2 by omega))

theorem Z2.flip_flip (z : Z2) : z.flip.flip = z := by
  induction z using Quotient.ind with
  | _ n => exact Quotient.sound (s := Parity) (show (n+1+1) % 2 = n % 2 by omega)

theorem poly {α : Sort u} {β : Sort v} (f : α → β) (a b : α) (h : a = b) : f a = f b := by
  subst h; rfl

theorem em_use (p : Prop) : ¬¬p → p := fun h => (Classical.em p).elim id (fun n => absurd n h)

theorem calc_use (a b c : Nat) (h1 : a ≤ b) (h2 : b < c) : a < c + 1 := by
  calc a ≤ b := h1
    _ < c := h2
    _ < c + 1 := Nat.lt_succ_self c

theorem let_have (n : Nat) : ∃ m, m > n ∧ m % 2 = 0 := by
  let k := 2 * n + 2
  have h : k > n := by omega
  exact ⟨k, h, by omega⟩

theorem unicode_names (α₁ : Nat) («weird name» : Nat) (ℓ' : Nat) : α₁ + «weird name» + ℓ' = ℓ' + «weird name» + α₁ := by omega

def «my fun» (x_very_long_name : Nat) : Nat := x_very_long_name + 1

theorem chars : "a\nb_{c}#\\ 漢" ≠ "" := by decide

theorem big_number : (123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890 : Nat) > 0 := by decide

theorem long_list : ([1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30] : List Nat).length = 30 := rfl

private theorem hidden (n : Nat) : 0 + n = n := by induction n <;> simp

theorem uses_hidden (n : Nat) : 0 + (0 + n) = n := by rw [hidden, hidden]

theorem fin_thing (i : Fin 3) : i.val < 3 := i.isLt

theorem subtype_thing (x : {n : Nat // n > 3}) : x.val > 1 := Nat.lt_trans (by decide) x.property

theorem iff_thing (p q : Prop) (h : p ↔ q) : ¬p ↔ ¬q := by
  constructor
  · intro hp hq; exact hp (h.mpr hq)
  · intro hq hp; exact hq (h.mp hp)

theorem exists_unique_like : ∃ x : Nat, x + 3 = 5 ∧ ∀ y, y + 3 = 5 → y = x := ⟨2, rfl, fun y h => by omega⟩

namespace A
def f (n : Nat) := n + 1
end A
namespace B
def f (n : Nat) := n + 2
end B
theorem two_fs (n : Nat) : A.f (A.f n) = B.f n := rfl

theorem heq_thing {n m : Nat} (h : n = m) (x : Fin n) : HEq x (h ▸ x) := by subst h; rfl

def Vec' (α : Type) : Nat → Type
  | 0 => Unit
  | n+1 => α × Vec' α n

inductive Vec (α : Type) : Nat → Type where
  | nil : Vec α 0
  | cons : α → {n : Nat} → Vec α n → Vec α (n+1)

def Vec.head {α n} : Vec α (n+1) → α
  | .cons a _ => a

def Vec.sum : {n : Nat} → Vec Nat n → Nat
  | _, .nil => 0
  | _, .cons a v => a + v.sum

inductive Empty' : Type
def Empty'.elim {α : Sort u} : Empty' → α := fun e => nomatch e

coinductive Infinite : Nat → Prop where
  | step : ∀ n, Infinite (n+1) → Infinite n
