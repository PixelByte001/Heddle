//! The part of the kernel needed for translation: weak head normal form and type inference.
//! (Checking is Lean's job; this only answers "what is the type of this term?")

use crate::env::*;
use std::collections::HashMap;

pub struct Local {
    pub name: String,
    pub ty: E,
    pub value: Option<E>,
}

pub struct Kernel {
    pub env: Env,
    pub locals: Vec<Local>,
    infer_memo: HashMap<E, E>,
    fuel: u32,
}

pub type R<T> = Result<T, String>;

impl Kernel {
    pub fn new(env: Env) -> Kernel {
        Kernel { env, locals: vec![], infer_memo: HashMap::new(), fuel: 0 }
    }
    pub fn reset(&mut self) {
        self.locals.clear();
        self.infer_memo = HashMap::new();
        self.env.clear_scratch();
    }
    pub fn fvar(&mut self, name: String, ty: E, value: Option<E>) -> E {
        let id = self.locals.len() as u32;
        self.locals.push(Local { name, ty, value });
        self.env.mk(Term::FVar(id))
    }
    pub fn decl(&self, n: N) -> R<&Decl> {
        self.env.decls.get(&n).ok_or_else(|| format!("`{}` is not in the export file", self.env.n(n)))
    }

    /// Apply `f` to `args`, performing the beta steps this creates at the head.
    pub fn beta(&mut self, mut f: E, args: &[E]) -> E {
        let mut i = 0;
        while i < args.len() {
            match *self.env.t(f) {
                Term::Lam(_, _, b, _) => {
                    f = self.env.inst(b, args[i]);
                    i += 1;
                }
                _ => break,
            }
        }
        self.env.app(f, &args[i..])
    }

    pub fn unfold(&mut self, n: N, us: U) -> Option<E> {
        let d = self.env.decls.get(&n)?;
        let (v, ps) = (d.value()?, d.level_params.clone());
        let us = self.env.us(us).to_vec();
        Some(self.env.subst_levels(v, &ps, &us))
    }

    pub fn whnf(&mut self, mut e: E) -> E {
        for _ in 0..10_000 {
            let (f, args) = self.env.spine(e);
            match self.env.t(f).clone() {
                Term::Lam(..) if !args.is_empty() => e = self.beta(f, &args),
                Term::Let(_, _, v, b) => {
                    let b = self.env.inst(b, v);
                    e = self.env.app(b, &args);
                }
                Term::FVar(i) => match self.locals[i as usize].value {
                    Some(v) => e = self.beta(v, &args),
                    None => return e,
                },
                Term::Proj(_, idx, s) => {
                    let s = self.whnf(s);
                    let (c, cargs) = self.env.spine(s);
                    let params = match self.env.t(c) {
                        Term::Const(c, _) => match self.env.decls.get(c).map(|d| &d.kind) {
                            Some(Kind::Ctor { params, .. }) => *params,
                            _ => return e,
                        },
                        _ => return e,
                    };
                    match cargs.get((params + idx) as usize) {
                        Some(&x) => e = self.beta(x, &args),
                        None => return e,
                    }
                }
                Term::Const(n, us) => {
                    if let Some(r) = self.iota(n, us, &args) {
                        e = r;
                    } else if matches!(self.env.decls.get(&n).map(|d| &d.kind), Some(Kind::Def(_))) {
                        let v = self.unfold(n, us).unwrap();
                        e = self.beta(v, &args);
                    } else {
                        return e;
                    }
                }
                _ => return e,
            }
            // Bounded so that a pathological term cannot hang the translator.
            self.fuel = self.fuel.wrapping_add(1);
        }
        e
    }

    /// Recursor and quotient computation rules.
    fn iota(&mut self, n: N, us: U, args: &[E]) -> Option<E> {
        let d = self.env.decls.get(&n)?;
        if matches!(d.kind, Kind::Quot) {
            let major = match self.env.n(n) {
                "Quot.lift" => 5,
                "Quot.ind" => 4,
                _ => return None,
            };
            let m = self.whnf(*args.get(major)?);
            let (c, cargs) = self.env.spine(m);
            let is_mk = matches!(self.env.t(c), Term::Const(c, _) if self.env.n(*c) == "Quot.mk");
            if !is_mk || cargs.len() != 3 {
                return None;
            }
            let r = self.env.app(args[3], &[cargs[2]]);
            return Some(self.env.app(r, &args[major + 1..]));
        }
        let (params, indices, motives, minors, rules, ps) = match &d.kind {
            Kind::Rec { params, indices, motives, minors, rules } => (*params, *indices, *motives, *minors, rules.clone(), d.level_params.clone()),
            _ => return None,
        };
        let prefix = (params + motives + minors) as usize;
        let major = prefix + indices as usize;
        let mut m = self.whnf(*args.get(major)?);
        if let Term::Nat(s) = *self.env.t(m) {
            let v: u128 = self.env.lit(s).parse().ok()?;
            m = if v == 0 {
                let z = self.env.lookup_name("Nat.zero")?;
                let none = self.env.level_list(vec![]);
                self.env.mk(Term::Const(z, none))
            } else {
                let succ = self.env.lookup_name("Nat.succ")?;
                let none = self.env.level_list(vec![]);
                let succ = self.env.mk(Term::Const(succ, none));
                let lit = self.env.literal(&(v - 1).to_string());
                let pred = self.env.mk(Term::Nat(lit));
                self.env.mk(Term::App(succ, pred))
            };
        }
        let (c, cargs) = self.env.spine(m);
        let cname = match self.env.t(c) {
            Term::Const(c, _) => *c,
            _ => return None,
        };
        let &(_, nfields, rhs) = rules.iter().find(|r| r.0 == cname)?;
        let us = self.env.us(us).to_vec();
        let rhs = self.env.subst_levels(rhs, &ps, &us);
        let fields = cargs.get(cargs.len().checked_sub(nfields as usize)?..)?.to_vec();
        let mut r = self.beta(rhs, &args[..prefix]);
        r = self.beta(r, &fields);
        Some(self.beta(r, &args[major + 1..]))
    }

    pub fn infer(&mut self, e: E) -> R<E> {
        if let Some(&t) = self.infer_memo.get(&e) {
            return Ok(t);
        }
        let t = match self.env.t(e).clone() {
            Term::BVar(_) => return Err("loose bound variable".into()),
            Term::FVar(i) => self.locals[i as usize].ty,
            Term::Sort(l) => {
                let s = self.env.level(Level::Succ(l));
                self.env.mk(Term::Sort(s))
            }
            Term::Const(n, us) => {
                let d = self.decl(n)?;
                let (ty, ps) = (d.ty, d.level_params.clone());
                let us = self.env.us(us).to_vec();
                self.env.subst_levels(ty, &ps, &us)
            }
            Term::App(..) => {
                let (f, args) = self.env.spine(e);
                let mut t = self.infer(f)?;
                for a in args {
                    t = self.pi_body(t, a)?;
                }
                t
            }
            Term::Lam(n, ty, body, bi) => {
                let x = self.fvar(self.env.n(n).to_string(), ty, None);
                let b = self.env.inst(body, x);
                let bt = self.infer(b)?;
                let bt = self.close(bt, x);
                self.env.mk(Term::Pi(n, ty, bt, bi))
            }
            Term::Pi(n, ty, body, _) => {
                let a = self.sort_of(ty)?;
                let x = self.fvar(self.env.n(n).to_string(), ty, None);
                let b = self.env.inst(body, x);
                let b = self.sort_of(b)?;
                let l = self.env.level(Level::IMax(a, b));
                self.env.mk(Term::Sort(l))
            }
            Term::Let(_, _, v, body) => {
                let b = self.env.inst(body, v);
                self.infer(b)?
            }
            Term::Proj(s, idx, x) => {
                let xt = self.infer(x)?;
                let xt = self.whnf(xt);
                let (h, targs) = self.env.spine(xt);
                let us = match self.env.t(h) {
                    Term::Const(_, us) => *us,
                    _ => return Err("projection from a non-structure".into()),
                };
                let (ctor, params) = match self.decl(s)?.kind {
                    Kind::Induct { ref ctors, params, .. } if !ctors.is_empty() => (ctors[0], params),
                    _ => return Err("projection from a non-structure".into()),
                };
                let c = self.env.mk(Term::Const(ctor, us));
                let mut t = self.infer(c)?;
                for i in 0..params {
                    let a = *targs.get(i as usize).ok_or("bad projection")?;
                    t = self.pi_body(t, a)?;
                }
                for i in 0..idx {
                    let p = self.env.mk(Term::Proj(s, i, x));
                    t = self.pi_body(t, p)?;
                }
                let t = self.whnf(t);
                match *self.env.t(t) {
                    Term::Pi(_, d, _, _) => d,
                    _ => return Err("bad projection".into()),
                }
            }
            Term::Nat(_) | Term::Str(_) => {
                let n = if matches!(self.env.t(e), Term::Nat(_)) { "Nat" } else { "String" };
                let n = self.env.name(n);
                let none = self.env.level_list(vec![]);
                self.env.mk(Term::Const(n, none))
            }
        };
        self.infer_memo.insert(e, t);
        Ok(t)
    }

    fn pi_body(&mut self, t: E, arg: E) -> R<E> {
        let t = if matches!(self.env.t(t), Term::Pi(..)) { t } else { self.whnf(t) };
        match *self.env.t(t) {
            Term::Pi(_, _, b, _) => Ok(self.env.inst(b, arg)),
            _ => Err("application of a non-function".into()),
        }
    }

    /// Turn the free variable `x` back into bound variable 0.
    fn close(&mut self, e: E, x: E) -> E {
        fn go(k: &mut Kernel, e: E, x: E, d: u32, memo: &mut HashMap<(E, u32), E>) -> E {
            if e == x {
                return k.env.mk(Term::BVar(d));
            }
            if let Some(&r) = memo.get(&(e, d)) {
                return r;
            }
            let new = match k.env.t(e).clone() {
                Term::App(f, a) => Term::App(go(k, f, x, d, memo), go(k, a, x, d, memo)),
                Term::Lam(n, t, b, bi) => Term::Lam(n, go(k, t, x, d, memo), go(k, b, x, d + 1, memo), bi),
                Term::Pi(n, t, b, bi) => Term::Pi(n, go(k, t, x, d, memo), go(k, b, x, d + 1, memo), bi),
                Term::Let(n, t, v, b) => Term::Let(n, go(k, t, x, d, memo), go(k, v, x, d, memo), go(k, b, x, d + 1, memo)),
                Term::Proj(s, i, y) => Term::Proj(s, i, go(k, y, x, d, memo)),
                t => t,
            };
            let r = k.env.mk(new);
            memo.insert((e, d), r);
            r
        }
        go(self, e, x, 0, &mut HashMap::new())
    }

    fn sort_of(&mut self, ty: E) -> R<L> {
        let s = self.infer(ty)?;
        let s = self.whnf(s);
        match *self.env.t(s) {
            Term::Sort(l) => Ok(l),
            _ => Err("expected a type".into()),
        }
    }
    fn level_is_zero(&self, l: L) -> bool {
        match self.env.levels[l as usize] {
            Level::Zero => true,
            Level::Max(a, b) => self.level_is_zero(a) && self.level_is_zero(b),
            Level::IMax(_, b) => self.level_is_zero(b),
            _ => false,
        }
    }
    /// Is `ty` a proposition, i.e. does it live in `Prop`?
    pub fn is_prop(&mut self, ty: E) -> bool {
        self.sort_of(ty).map(|l| self.level_is_zero(l)).unwrap_or(false)
    }
    /// Is `e` a proof, i.e. is its type a proposition?
    pub fn is_proof(&mut self, e: E) -> bool {
        match self.infer(e) {
            Ok(t) => self.is_prop(t),
            Err(_) => false,
        }
    }
}
