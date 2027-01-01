universe u v w

structure Group' (G : Type u) where
  mul : G → G → G
  one : G
  inv : G → G
  mul_assoc : ∀ a b c, mul (mul a b) c = mul a (mul b c)
  one_mul : ∀ a, mul one a = a
  inv_mul : ∀ a, mul (inv a) a = one

theorem Group'.mul_one {G} (g : Group' G) (a : G) : g.mul a g.one = a := by
  have h : g.mul a (g.inv a) = g.one := by
    calc g.mul a (g.inv a) = g.mul g.one (g.mul a (g.inv a)) := (g.one_mul _).symm
      _ = g.mul (g.mul (g.inv (g.inv a)) (g.inv a)) (g.mul a (g.inv a)) := by rw [g.inv_mul]
      _ = g.mul (g.inv (g.inv a)) (g.mul (g.mul (g.inv a) a) (g.inv a)) := by simp only [g.mul_assoc]
      _ = g.one := by rw [g.inv_mul, g.one_mul, g.inv_mul]
  rw [← g.inv_mul a, ← g.mul_assoc, h, g.one_mul]

inductive Expr where
  | lit (n : Nat)
  | add (a b : Expr)
  | mul (a b : Expr)

def Expr.eval : Expr → Nat
  | lit n => n
  | add a b => a.eval + b.eval
  | mul a b => a.eval * b.eval

def Expr.swap : Expr → Expr
  | lit n => lit n
  | add a b => add b.swap a.swap
  | mul a b => mul b.swap a.swap

theorem Expr.eval_swap (e : Expr) : e.swap.eval = e.eval := by
  induction e with
  | lit n => rfl
  | add a b iha ihb => simp [Expr.swap, Expr.eval, iha, ihb, Nat.add_comm]
  | mul a b iha ihb => simp [Expr.swap, Expr.eval, iha, ihb, Nat.mul_comm]

def Even' (n : Nat) : Prop := ∃ k, n = 2 * k

theorem even_add {a b : Nat} : Even' a → Even' b → Even' (a + b) := by
  intro ⟨x, hx⟩ ⟨y, hy⟩
  exact ⟨x + y, by omega⟩

def Injective {α : Sort u} {β : Sort v} (f : α → β) : Prop := ∀ ⦃a b⦄, f a = f b → a = b

theorem Injective.comp {α β γ} {g : β → γ} {f : α → β} (hg : Injective g) (hf : Injective f) : Injective (g ∘ f) :=
  fun _ _ h => hf (hg h)

theorem cantor {α : Type u} (f : α → α → Prop) : ¬ ∀ p : α → Prop, ∃ a, f a = p := by
  intro h
  obtain ⟨a, ha⟩ := h (fun x => ¬ f x x)
  have : f a a ↔ ¬ f a a := Iff.of_eq (congrFun ha a)
  exact (fun hn : ¬ f a a => hn (this.mpr hn)) (fun hp => this.mp hp hp)

def fib : Nat → Nat
  | 0 => 0
  | 1 => 1
  | n+2 => fib n + fib (n+1)

theorem fib_pos : ∀ n, 0 < n → 0 < fib n
  | 1, _ => by decide
  | n+2, _ => by
    have := fib_pos (n+1) (by omega)
    simp [fib]; omega

mutual
theorem ev_all : ∀ n : Nat, n % 2 = 0 ∨ n % 2 = 1
  | 0 => Or.inl rfl
  | n+1 => (od_all n).elim (fun h => Or.inr (by omega)) (fun h => Or.inl (by omega))
theorem od_all : ∀ n : Nat, n % 2 = 0 ∨ n % 2 = 1
  | 0 => Or.inl rfl
  | n+1 => (ev_all n).elim (fun h => Or.inr (by omega)) (fun h => Or.inl (by omega))
end

instance : Inhabited Expr := ⟨Expr.lit 0⟩

def sumTo (n : Nat) : Nat := go n 0
where go : Nat → Nat → Nat
  | 0, acc => acc
  | k+1, acc => go k (acc + k + 1)

def arr (a : Array Nat) (i : Nat) (h : i < a.size) : Nat := a[i]'h + a.size

def words (s : String) : Nat := s.length

theorem lv {α : Type u} {β : Type (max u v)} (x : α) (y : β) : (x, y).1 = x := rfl

def fill (x : UInt8) (y : Fin 5) (f : Float) : UInt8 × Fin 5 × Float := (x + 1, y * y, f / 2.5)

theorem classical_choice (p : Nat → Prop) (h : ∃ n, p n) : p (Classical.choose h) := Classical.choose_spec h

noncomputable def pick (h : ∃ n : Nat, n > 5) : Nat := Classical.choose h

structure Pos where
  val : Nat
  pos : val > 0

def Pos.double (p : Pos) : Pos := ⟨p.val * 2, by have := p.pos; omega⟩

def sigma_ex : (Σ n : Nat, Fin (n+1)) := ⟨0, 0⟩
