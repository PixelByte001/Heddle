//! Proof terms written the way proofs are written in a paper.

use crate::env::*;
use crate::latex::ident;
use crate::tex::Tr;
use std::collections::HashSet;

pub fn is_aux(name: &str) -> bool {
    name.split('.').any(|p| p.starts_with("_proof") || p.starts_with("match_") || p == "_f")
}

/// Namespaces whose lemmas only occur inside certificates produced by decision procedures.
const AUTOMATION: &[(&str, &str)] = &[
    ("Lean.Omega.", "linear integer arithmetic"),
    ("Lean.Grind.", "congruence closure and arithmetic reasoning"),
    ("Mathlib.Tactic.Linarith.", "linear arithmetic"),
    ("Linarith.", "linear arithmetic"),
    ("Mathlib.Tactic.Ring.", "the ring axioms (both sides have the same normal form)"),
    ("Mathlib.Tactic.Abel.", "the axioms of commutative groups"),
    ("Mathlib.Meta.NormNum.", "numerical computation"),
    ("Mathlib.Meta.Positivity.", "positivity of the constituent terms"),
];

/// Heads that are steps of reasoning, not results one cites.
const STRUCTURAL: &[&str] = &[
    "id", "Eq.refl", "rfl", "Iff.refl", "Iff.rfl", "Eq.trans", "Trans.trans", "Iff.trans", "Eq.symm", "Iff.symm", "congrArg", "congrFun", "congrFun'", "congr",
    "propext", "of_eq_true", "eq_true", "eq_self", "True.intro", "Eq.mpr", "Eq.mp", "And.intro", "Iff.intro", "Or.inl", "Or.inr", "Exists.intro", "sorryAx",
    "of_decide_eq_true", "dite", "Decidable.byContradiction", "Classical.byContradiction", "Decidable.byCases", "Classical.byCases", "Eq.ndrec", "Eq.rec",
    "Eq.subst", "absurd", "False.elim", "Or.elim", "Exists.elim", "And.left", "And.right", "le_trans", "lt_trans", "lt_of_lt_of_le", "lt_of_le_of_lt",
    "Nat.le_trans", "Nat.lt_trans", "Nat.lt_of_lt_of_le", "Nat.lt_of_le_of_lt",
];

fn is_eliminator(n: &str) -> bool {
    [".casesOn", ".casesAuxOn", ".rec", ".recOn", ".recAux", ".brecOn"].iter().any(|s| n.ends_with(s))
}

const TRANSITIVITY: &[&str] = &[
    "Eq.trans", "Trans.trans", "Iff.trans", "le_trans", "lt_trans", "lt_of_lt_of_le", "lt_of_le_of_lt", "Nat.le_trans", "Nat.lt_trans", "Nat.lt_of_lt_of_le",
    "Nat.lt_of_le_of_lt",
];

const MAX_INDENT: usize = 40;

/// A chain of relations: a first term, then (relation, next term, reason).
type Chain = (E, Vec<(&'static str, E, String)>);

fn and_list(v: &[String]) -> String {
    match v.len() {
        0 => String::new(),
        1 => v[0].clone(),
        n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]),
    }
}

impl Tr {
    // ---- layout ----

    /// Adds a sentence, after defining any abbreviation it uses.
    pub fn say(&mut self, s: String) {
        for d in std::mem::take(&mut self.pending) {
            self.out.push(format!("Write {d}."));
        }
        self.out.push(s);
    }
    // TeX allows only a few hundred nested groups; beyond this depth blocks are not indented further.
    fn indent(&mut self) {
        self.depth_ind += 1;
        if self.depth_ind <= MAX_INDENT {
            self.out.push(r"\begin{indented}".into());
        }
    }
    fn dedent(&mut self) {
        if self.depth_ind <= MAX_INDENT {
            self.out.push(r"\end{indented}".into());
        }
        self.depth_ind -= 1;
    }
    /// The finished proof.
    pub fn text(&self) -> String {
        self.out.iter().filter(|l| !l.is_empty()).map(String::as_str).collect::<Vec<_>>().join("\n\n")
    }

    // ---- types and goals ----

    pub fn type_of(&mut self, e: E) -> E {
        match self.k.infer(e) {
            Ok(t) => self.hb(t),
            Err(_) => e,
        }
    }
    pub fn as_pi(&mut self, t: E) -> E {
        if matches!(self.k.env.t(t), Term::Pi(..)) {
            return t;
        }
        let t = self.hb(t);
        if matches!(self.k.env.t(t), Term::Pi(..)) { t } else { self.k.whnf(t) }
    }
    /// The type each argument of `f` is required to have.
    fn domains(&mut self, f: E, args: &[E]) -> Vec<E> {
        let mut ty = self.k.infer(f).ok();
        let mut out = vec![];
        for &a in args {
            let mut dom = None;
            if let Some(t) = ty {
                let t = self.as_pi(t);
                if let Term::Pi(_, d, body, _) = *self.k.env.t(t) {
                    dom = Some(self.hb(d));
                    ty = Some(self.k.env.inst(body, a));
                } else {
                    ty = None;
                }
            }
            out.push(match dom {
                Some(d) => d,
                None => self.type_of(a),
            });
        }
        out
    }
    fn name_of(&self, e: E) -> Option<&str> {
        let n = self.k.env.head_const(e)?;
        if self.user.contains(&n) { None } else { Some(self.k.env.n(n)) }
    }
    fn is_below(&self, ty: E) -> bool {
        self.k.env.head_const(ty).is_some_and(|c| self.k.env.n(c).ends_with(".below"))
    }
    fn is_recursion_bundle(&mut self, a: E) -> bool {
        let t = self.type_of(a);
        self.is_below(t) || self.from_below(a)
    }

    /// `below` variables bundle the recursive hypotheses of structural recursion.
    fn from_below(&mut self, mut e: E) -> bool {
        e = self.k.env.spine(e).0;
        while let Term::Proj(_, _, x) = *self.k.env.t(e) {
            e = x;
        }
        let (f, _) = self.k.env.spine(e);
        match *self.k.env.t(f) {
            Term::FVar(i) => {
                let t = self.k.locals[i as usize].ty;
                self.is_below(t)
            }
            _ => false,
        }
    }

    /// The hypotheses (with their numbers) that occur in a term.
    fn hypotheses_in(&mut self, e: E) -> Vec<String> {
        let (mut todo, mut seen, mut found) = (vec![e], HashSet::new(), vec![]);
        while let Some(e) = todo.pop() {
            if !seen.insert(e) {
                continue;
            }
            match *self.k.env.t(e) {
                Term::FVar(i) => {
                    if let Some(&t) = self.tags.get(&i) {
                        found.push(t);
                    }
                }
                Term::App(f, a) => todo.extend([f, a]),
                Term::Lam(_, t, b, _) | Term::Pi(_, t, b, _) => todo.extend([t, b]),
                Term::Let(_, t, v, b) => todo.extend([t, v, b]),
                Term::Proj(_, _, x) => todo.push(x),
                _ => {}
            }
        }
        found.sort_unstable();
        found.dedup();
        found.iter().map(|t| format!("({t})")).collect()
    }

    /// Which decision procedure produced this subterm, if any.
    fn automation(&mut self, root: E) -> Option<&'static str> {
        if self.expand_automation {
            return None;
        }
        let (mut todo, mut seen, mut consts) = (vec![root], HashSet::new(), HashSet::new());
        while let Some(e) = todo.pop() {
            if !seen.insert(e) {
                continue;
            }
            match *self.k.env.t(e) {
                Term::Const(c, _) => {
                    let s = self.k.env.n(c);
                    if let Some((_, d)) = AUTOMATION.iter().find(|(p, _)| s.starts_with(p)) {
                        if !self.user.contains(&c) {
                            return Some(d);
                        }
                    }
                    // Look inside extracted subproofs.
                    if s.contains("_proof") && consts.insert(c) {
                        todo.extend(self.k.env.decls.get(&c).and_then(|d| d.value()));
                    }
                }
                Term::App(f, a) => todo.extend([f, a]),
                Term::Lam(_, t, b, _) | Term::Pi(_, t, b, _) => todo.extend([t, b]),
                Term::Let(_, t, v, b) => todo.extend([t, v, b]),
                Term::Proj(_, _, x) => todo.push(x),
                _ => {}
            }
        }
        None
    }

    // ---- short justifications ----

    /// A phrase naming why `p` holds, when no separate argument is needed.
    fn brief(&mut self, p: E, depth: u32) -> Option<String> {
        match *self.k.env.t(p) {
            Term::FVar(i) => self.tags.get(&i).map(|t| format!("({t})")),
            Term::Const(n, _) => {
                if is_aux(self.k.env.n(n)) || !self.is_theorem(n) || self.k.env.n(n) == "sorryAx" {
                    None
                } else {
                    Some(self.cite(n))
                }
            }
            Term::Proj(_, _, x) => {
                if self.from_below(p) {
                    Some("the induction hypothesis".into())
                } else {
                    self.brief(x, depth)
                }
            }
            Term::App(..) => {
                if self.name_of(self.k.env.spine(p).0) == Some("eq_self") {
                    return Some("reflexivity".into());
                }
                if self.from_below(p) {
                    return Some("the induction hypothesis".into());
                }
                let (f, args) = self.k.env.spine(p);
                if let Some(name) = self.name_of(f).map(String::from) {
                    match name.as_str() {
                        "And.left" | "And.right" if args.len() >= 3 => {
                            let mut s = self.brief(args[2], depth)?;
                            let mut objects = vec![];
                            for &a in &args[3..] {
                                if self.k.is_proof(a) {
                                    s += &format!(" applied to {}", self.brief(a, depth + 1)?);
                                } else {
                                    objects.push(format!("${}$", self.math(a, 0)));
                                }
                            }
                            if !objects.is_empty() {
                                s += &format!(" (applied to {})", and_list(&objects));
                            }
                            return Some(s);
                        }
                        "Eq.symm" | "Iff.symm" | "eq_true" => return self.brief(*args.last()?, depth),
                        _ => {}
                    }
                    if STRUCTURAL.contains(&name.as_str()) || is_aux(&name) || is_eliminator(&name) || AUTOMATION.iter().any(|(q, _)| name.starts_with(q)) {
                        return None;
                    }
                }
                if depth >= 2 || !matches!(self.k.env.t(f), Term::Const(..) | Term::FVar(_)) {
                    return None;
                }
                let rule = self.brief(f, depth + 1)?;
                let (explicit, _) = self.split_args(f, &args);
                let (mut objects, mut facts) = (vec![], vec![]);
                for &a in &args {
                    if self.k.is_proof(a) {
                        facts.push(self.brief(a, depth + 1)?);
                    } else if explicit.contains(&a) {
                        objects.push(format!("${}$", self.math(a, 0)));
                    }
                }
                let head_is_hypothesis = matches!(self.k.env.t(f), Term::FVar(_));
                let facts: Vec<String> = facts.into_iter().map(|x| if x.contains(" with ") || x.contains(" applied to ") { format!("[{x}]") } else { x }).collect();
                let mut s = rule;
                if head_is_hypothesis && objects.is_empty() && !facts.is_empty() {
                    return Some(format!("{s} applied to {}", and_list(&facts)));
                }
                if !objects.is_empty() && objects.iter().map(String::len).sum::<usize>() < 200 {
                    s += &format!(" (applied to {})", and_list(&objects));
                }
                if !facts.is_empty() {
                    s += &format!(" with {}", and_list(&facts));
                }
                Some(s)
            }
            _ => None,
        }
    }

    /// A short justification if there is one; otherwise prove the fact first and number it.
    fn justify(&mut self, p: E, goal: E) -> String {
        if let Some(b) = self.brief(p, 0) {
            return b;
        }
        if matches!(self.name_of(p), Some("Eq.refl" | "rfl" | "Iff.rfl" | "Iff.refl")) {
            return "definition".into();
        }
        let s = self.statement(goal);
        self.next_tag += 1;
        let t = self.next_tag;
        self.say(format!("Claim ({t}): {s}."));
        self.indent();
        self.proof(p, goal);
        self.dedent();
        format!("({t})")
    }

    // ---- equational reasoning ----

    fn relation(&mut self, ty: E) -> Option<(&'static str, E, E)> {
        let ty = self.hb(ty);
        let name = self.name_of(ty)?.to_string();
        let (_, a) = self.k.env.spine(ty);
        let n = a.len();
        if n < 2 {
            return None;
        }
        let sym = match (name.as_str(), n) {
            ("Eq", 3) => {
                if matches!(self.k.env.t(a[0]), Term::Sort(l) if matches!(self.k.env.levels[*l as usize], Level::Zero)) { r"\iff" } else { "=" }
            }
            ("Iff", 2) => r"\iff",
            ("LT.lt", 4) | ("Nat.lt", 2) => "<",
            ("LE.le", 4) | ("Nat.le", 2) => r"\le",
            ("GT.gt", 4) => ">",
            ("GE.ge", 4) => r"\ge",
            _ => return None,
        };
        Some((sym, a[n - 2], a[n - 1]))
    }

    fn leaf(&mut self, p: E) -> Option<Chain> {
        let ty = self.type_of(p);
        let (sym, l, r) = self.relation(ty)?;
        let why = self.justify(p, ty);
        // Every chain reads from small to large, so that consecutive steps compose.
        match (sym, self.name_of(ty)) {
            (">", _) => Some((r, vec![("<", l, why)])),
            (r"\ge", Some("GE.ge")) => Some((r, vec![(r"\le", l, why)])),
            _ => Some((l, vec![(sym, r, why)])),
        }
    }

    /// A step that cannot be taken apart: it is justified as a whole, and must not be
    /// taken apart again while that justification is written.
    fn atomic(&mut self, p: E) -> Option<Chain> {
        self.unjoinable.insert(p);
        self.leaf(p)
    }

    /// The two sides of the fact proved by `p`, read from small to large.
    fn ends(&mut self, p: E) -> Option<(E, E)> {
        let ty = self.type_of(p);
        let (sym, l, r) = self.relation(ty)?;
        let l = self.hb(l);
        let r = self.hb(r);
        Some(if sym == ">" || self.name_of(ty) == Some("GE.ge") { (r, l) } else { (l, r) })
    }

    /// Do two terms appear identically in the text?
    fn same_text(&mut self, a: E, b: E) -> bool {
        if self.k.env.same(a, b) {
            return true;
        }
        let mark = self.mark();
        let x = self.math(a, 0);
        self.release(mark);
        let y = self.math(b, 0);
        self.release(mark);
        x == y
    }

    fn map_chain(&mut self, c: Chain, f: &dyn Fn(&mut Tr, E) -> E) -> Chain {
        let start = f(self, c.0);
        let steps = c.1.into_iter().map(|(s, t, w)| (s, f(self, t), w)).collect();
        (start, steps)
    }

    /// Flatten transitivity, symmetry and congruence into a chain of elementary steps.
    fn chain(&mut self, p: E, depth: u32) -> Option<Chain> {
        let (f, args) = self.k.env.spine(p);
        let name = match self.name_of(f) {
            Some(n) if depth < 60 => n.to_string(),
            _ => return self.leaf(p),
        };
        let n = args.len();
        match (name.as_str(), n) {
            (t, _) if TRANSITIVITY.contains(&t) && n >= 2 && self.k.is_proof(args[n - 2]) && self.k.is_proof(args[n - 1]) => {
                // Decided from the two statements alone, before anything is written.
                if let (Some((_, end)), Some((start, _))) = (self.ends(args[n - 2]), self.ends(args[n - 1])) {
                    if !self.same_text(end, start) {
                        return self.atomic(p);
                    }
                }
                let mut a = self.chain(args[n - 2], depth + 1)?;
                let b = self.chain(args[n - 1], depth + 1)?;
                a.1.extend(b.1);
                Some(a)
            }
            ("Eq.symm", 4) | ("Iff.symm", 3) => {
                let (start, steps) = self.chain(args[n - 1], depth + 1)?;
                // Only symmetric relations can be read backwards.
                if steps.iter().any(|s| !matches!(s.0, "=" | r"\iff")) {
                    return self.atomic(p);
                }
                let mut points = vec![start];
                points.extend(steps.iter().map(|s| s.1));
                let mut back = vec![];
                for i in (0..steps.len()).rev() {
                    back.push((steps[i].0, points[i], steps[i].2.clone()));
                }
                Some((points[steps.len()], back))
            }
            ("congrArg", 6) => {
                let g = args[4];
                let c = self.chain(args[5], depth + 1)?;
                Some(self.map_chain(c, &|t, x| t.k.beta(g, &[x])))
            }
            ("congrFun" | "congrFun'", 6) => {
                let a = args[5];
                let c = self.chain(args[4], depth + 1)?;
                let mut c = self.map_chain(c, &|t, x| t.k.beta(x, &[a]));
                // A hypothesis about two functions, used at one argument: say which.
                if !self.k.is_proof(a) {
                    let at = self.math(a, 0);
                    for s in &mut c.1 {
                        if s.2.starts_with('(') && !s.2.contains(" at $") && at.len() < 60 {
                            s.2 = format!("{} at ${at}$", s.2);
                        }
                    }
                }
                Some(c)
            }
            ("congr", 8) => {
                let (g, a1) = (args[3], args[4]);
                let c1 = self.chain(args[6], depth + 1)?;
                let c2 = self.chain(args[7], depth + 1)?;
                let mut c1 = self.map_chain(c1, &|t, x| t.k.beta(x, &[a1]));
                let c2 = self.map_chain(c2, &|t, x| t.k.beta(g, &[x]));
                c1.1.extend(c2.1);
                Some(c1)
            }
            ("Eq.refl" | "rfl", 2) => Some((args[1], vec![])),
            ("Iff.refl", 1) => Some((args[0], vec![])),
            ("id", 2) => self.chain(args[1], depth + 1),
            ("propext", 3) => {
                let ty = self.type_of(args[2]);
                let why = self.justify(args[2], ty);
                Some((args[0], vec![(r"\iff", args[1], why)]))
            }
            _ => self.leaf(p),
        }
    }

    /// Print a chain. Returns false if it was empty (both ends coincide).
    fn show_chain(&mut self, mut c: Chain) -> bool {
        let mut last = c.0;
        c.1.retain(|s| {
            let keep = !matches!(s.0, "=" | r"\iff") || !self.k.env.same(last, s.1);
            last = s.1;
            keep
        });
        let prop = c.1.first().is_some_and(|s| s.0 == r"\iff") || self.k.is_prop(c.0);
        if prop {
            for s in &mut c.1 {
                if s.0 == "=" {
                    s.0 = r"\iff";
                }
            }
        }
        // A closing step "t = t is true" adds nothing.
        let n = c.1.len();
        if n >= 2 && c.1[n - 1].2 == "reflexivity" && self.name_of(c.1[n - 1].1) == Some("True") {
            c.1.pop();
        }
        let term = |t: &mut Tr, x: E| if prop { t.logic(x, 21) } else { t.math(x, 51) };
        match c.1.len() {
            0 => false,
            1 => {
                let (l, r) = (term(self, c.0), term(self, c.1[0].1));
                self.say(format!("By {}, ${l} {} {r}$.", c.1[0].2, c.1[0].0));
                true
            }
            _ => {
                self.say("We have".into());
                self.indent();
                let first = term(self, c.0);
                self.say(format!("${first}$"));
                for (sym, t, why) in &c.1 {
                    let t = term(self, *t);
                    self.say(format!(r"$\quad {sym} {t}$\hfill(by {why})"));
                }
                self.dedent();
                true
            }
        }
    }

    /// "is equivalent to" for a rewriting of the goal, with all the reasons.
    fn rewrite_goal(&mut self, h: E, old: E, new: E) {
        let Some(c) = self.chain(h, 0) else { return };
        let mut why: Vec<String> = c.1.iter().map(|s| s.2.clone()).filter(|w| w != "definition").collect();
        why.dedup();
        let (o, n) = (self.statement(old), self.statement(new));
        // Say so when the rewritten sides only match the two claims after unfolding.
        if !why.is_empty() {
            if let Some(&(_, end, _)) = c.1.last() {
                if self.k.is_prop(c.0) && !(self.same_text(c.0, old) && self.same_text(end, new)) && !(self.same_text(c.0, new) && self.same_text(end, old)) {
                    why.push("the definitions".into());
                }
            }
        }
        if why.is_empty() {
            self.say(format!("By definition, {o} is the same as {n}."));
        } else {
            self.say(format!("Rewriting by {}, the claim {o} becomes equivalent to {n}.", and_list(&why)));
        }
    }

    // ---- proofs ----

    pub fn proof(&mut self, e: E, goal: E) {
        // Lean shares repeated subproofs; so does the text. Without this, a proof with much
        // sharing would be written out exponentially often.
        let shareable = matches!(self.k.env.t(e), Term::App(..));
        if shareable {
            if let Some(&(line, g, label)) = self.proved.get(&e) {
                let label = match label {
                    Some(l) => l,
                    None => {
                        self.next_tag += 1;
                        let t = self.next_tag;
                        let s = self.statement(g);
                        let defs: String = std::mem::take(&mut self.pending).iter().map(|d| format!("Write {d}.\n\n")).collect();
                        self.out[line] = format!(r"{defs}\emph{{Argument ({t}), showing that {s}:}}");
                        self.proved.insert(e, (line, g, Some(t)));
                        t
                    }
                };
                let s = self.statement(goal);
                self.say(format!("As shown in ({label}), {s}."));
                return;
            }
        }
        let start = self.out.len();
        if shareable {
            self.out.push(String::new());
        }
        let mark = self.mark();
        self.proof_inner(e, goal);
        self.release(mark);
        // Only arguments of some length are worth pointing back to.
        if shareable && self.out.len() > start + 4 {
            self.proved.insert(e, (start, goal, None));
        }
    }

    fn proof_inner(&mut self, e: E, goal: E) {
        match *self.k.env.t(e) {
            Term::Lam(..) => self.introduce(e, goal),
            Term::Let(n, ty, v, body) => self.define(n, ty, v, body, goal),
            Term::FVar(i) => {
                let r = if self.tags.contains_key(&i) { self.var(i) } else { format!("${}$", self.var(i)) };
                let g = self.statement(goal);
                self.say(format!("This is {g}, which is {r}."));
            }
            Term::Const(n, us) => {
                if is_aux(self.k.env.n(n)) {
                    if let Some(a) = self.automation(e) {
                        let g = self.statement(goal);
                        self.say(format!("By {a}, {g}."));
                        return;
                    }
                    if let Some(v) = self.k.unfold(n, us) {
                        return self.proof(v, goal);
                    }
                }
                let c = self.cite(n);
                let g = self.statement(goal);
                self.say(format!("This is {c}: {g}."));
            }
            Term::Proj(_, _, x) => {
                let g = self.statement(goal);
                if self.from_below(e) {
                    self.say(format!("By the induction hypothesis, {g}."));
                } else {
                    let t = self.type_of(x);
                    let whole = self.justify(x, t);
                    self.say(format!("From {whole} we obtain {g}."));
                }
            }
            Term::App(..) => self.apply(e, goal),
            _ => {
                let t = self.math(e, 0);
                self.say(format!("The required term is ${t}$."));
            }
        }
    }

    /// Lambdas: "let" and "assume".
    fn introduce(&mut self, mut e: E, mut goal: E) {
        while let Term::Lam(n, ty, body, bi) = *self.k.env.t(e) {
            let pi = self.as_pi(goal);
            let (ty, gbody) = match *self.k.env.t(pi) {
                Term::Pi(_, d, b, _) => (self.hb(d), Some(b)),
                _ => (ty, None),
            };
            let negation = self.name_of(goal) == Some("Not");
            let prop = self.k.is_prop(ty);
            let below = self.is_below(ty);
            let decidable = self.k.env.head_const(ty).is_some_and(|c| self.k.env.n(c).starts_with("Decidable"));
            let desc = if prop { self.statement(ty) } else { String::new() };
            let set = if prop || matches!(self.k.env.t(ty), Term::Sort(_)) { String::new() } else { self.math(ty, 0) };
            let (x, name, b) = self.open(n, ty, body, None);
            let g = match gbody {
                Some(gb) => self.k.env.inst(gb, x),
                None => self.type_of(b),
            };
            if below || decidable {
            } else if prop {
                let t = self.tag(x);
                let end = match gbody.map(|_| self.name_of(g) == Some("False")) {
                    Some(true) => "; we derive a contradiction",
                    _ => "",
                };
                let verb = if negation || !end.is_empty() { "Suppose that" } else { "Assume that" };
                self.say(format!("{verb} {desc}~({t}){end}."));
            } else if let Term::Sort(l) = *self.k.env.t(ty) {
                let what = if matches!(self.k.env.levels[l as usize], Level::Zero) { "a proposition" } else { "a type" };
                self.say(format!("Let ${}$ be {what}.", ident(&name)));
            } else if bi == Bi::Inst {
                self.say(format!("Let ${}$ be the given structure ${set}$.", ident(&name)));
            } else {
                self.say(format!(r"Let ${} \in {set}$ be arbitrary.", ident(&name)));
            }
            e = b;
            goal = g;
        }
        self.proof(e, goal);
    }

    /// `let x := v; body` and `(fun x => body) v` (Lean's `have`).
    fn define(&mut self, n: N, ty: E, v: E, body: E, goal: E) {
        if self.k.is_prop(ty) {
            let s = self.statement(ty);
            let t = if let Some(b) = self.brief(v, 0) {
                self.next_tag += 1;
                let t = self.next_tag;
                self.say(format!("By {b}, {s}~({t})."));
                t
            } else {
                self.next_tag += 1;
                let t = self.next_tag;
                self.say(format!("We first show that {s}~({t})."));
                self.indent();
                self.proof(v, ty);
                self.dedent();
                t
            };
            let (x, _, b) = self.open(n, ty, body, None);
            if let Some(i) = self.fvar_id(x) {
                self.tags.insert(i, t);
            }
            self.proof(b, goal);
        } else {
            let t = self.math(ty, 51);
            let vs = self.math(v, 0);
            let (_, name, b) = self.open(n, ty, body, Some(v));
            self.say(format!(r"Put ${} := {vs} \in {t}$.", ident(&name)));
            self.proof(b, goal);
        }
    }

    fn apply(&mut self, e: E, goal: E) {
        let (f, args) = self.k.env.spine(e);
        let (n, us) = match *self.k.env.t(f) {
            Term::Const(n, us) => (n, us),
            Term::Lam(x, ty, body, _) => {
                if args.len() == 1 {
                    return self.define(x, ty, args[0], body, goal);
                }
                let r = self.k.beta(f, &args);
                return self.proof(r, goal);
            }
            _ => return self.generic(e, f, &args, goal),
        };
        let name = self.k.env.n(n).to_string();
        let user = self.user.contains(&n);

        if is_aux(&name) {
            // Extracted subproofs of decision procedures are summarised; other helpers are expanded.
            if !name.contains("match_") {
                if let Some(a) = self.automation(f) {
                    return self.by_automation(a, &args, goal);
                }
            }
            if let Some(v) = self.k.unfold(n, us) {
                let r = self.k.beta(v, &args);
                return self.proof(r, goal);
            }
        }
        if !user && !self.expand_automation {
            if let Some((_, a)) = AUTOMATION.iter().find(|(p, _)| name.starts_with(p)) {
                let used = self.hypotheses_in(e);
                let g = self.statement(goal);
                let from = if used.is_empty() { String::new() } else { format!(" from {}", and_list(&used)) };
                if self.name_of(goal) == Some("False") {
                    return self.say(format!("By {a}, the hypotheses{} are contradictory.", from.strip_prefix(" from").unwrap_or("")));
                }
                return self.say(format!("By {a}, {g} follows{from}."));
            }
        }
        if user {
            return self.generic(e, f, &args, goal);
        }

        match (name.as_str(), args.len()) {
            ("id", 2) => self.proof(args[1], goal),
            ("Eq.refl" | "rfl", 2) | ("Iff.refl", 1) | ("Iff.rfl", 1) => {
                let g = self.statement(goal);
                let trivially = self.relation(goal).is_some_and(|(_, l, r)| self.k.env.same(l, r));
                let why = if trivially { "trivially" } else { "by definition (both sides reduce to the same expression)" };
                self.say(format!("Here {g} holds {why}."));
            }
            ("True.intro" | "trivial", 0) => self.say("This is immediate.".into()),
            ("eq_self", 2) => self.say("This is an identity of the form $x = x$, hence true.".into()),
            ("congrArg", 6) | ("congr", 8) | ("congrFun" | "congrFun'", 6) | ("Eq.symm", 4) | ("Iff.symm", 3) | ("propext", 3) => self.equational(e, goal),
            (t, k) if TRANSITIVITY.contains(&t) && k >= 2 => self.equational(e, goal),
            ("of_eq_true", 2) => {
                if let Some(c) = self.chain(args[1], 0) {
                    let g = self.statement(goal);
                    if self.show_chain(c) {
                        self.say(format!("The last statement is true, hence {g}."));
                    } else {
                        self.say(format!("Hence {g}."));
                    }
                }
            }
            ("eq_true", 2) => {
                self.proof(args[1], args[0]);
                self.say("Hence the proposition is equivalent to $\\top$.".into());
            }
            ("Eq.mpr", 4) => {
                self.rewrite_goal(args[2], goal, args[1]);
                self.proof(args[3], args[1]);
            }
            ("Eq.mp", 4) => {
                let from = self.justify(args[3], args[0]);
                if let Some(c) = self.chain(args[2], 0) {
                    let g = self.statement(goal);
                    let why: Vec<String> = c.1.iter().map(|s| s.2.clone()).filter(|w| w != "definition").collect();
                    let by = if why.is_empty() { "by definition".to_string() } else { format!("rewriting by {}", and_list(&why)) };
                    self.say(format!("Starting from {from} and {by}, we obtain {g}."));
                }
            }
            ("And.intro", 4) => {
                let parts = [(args[2], args[0]), (args[3], args[1])];
                let short: Vec<Option<String>> = parts.iter().map(|p| self.brief(p.0, 0)).collect();
                if let [Some(a), Some(b)] = &short[..] {
                    let (x, y) = (self.statement(args[0]), self.statement(args[1]));
                    self.say(format!("Here {x} holds by {a}, and {y} holds by {b}."));
                } else {
                    self.say("We prove the two assertions in turn.".into());
                    for (label, (p, g)) in ["First", "Second"].iter().zip(parts) {
                        let gs = self.statement(g);
                        self.say(format!(r"\emph{{{label}}}, {gs}."));
                        self.indent();
                        self.proof(p, g);
                        self.dedent();
                    }
                }
            }
            ("Iff.intro", 4) => {
                let d = self.domains(f, &args);
                for (label, i) in [(r"($\Rightarrow$)", 2), (r"($\Leftarrow$)", 3)] {
                    self.say(format!(r"\emph{{{label}}}"));
                    self.indent();
                    self.proof(args[i], d[i]);
                    self.dedent();
                }
            }
            ("Or.inl" | "Or.inr", 3) => {
                let g = if name == "Or.inl" { args[0] } else { args[1] };
                let gs = self.statement(g);
                self.say(format!("It suffices to prove {gs}."));
                self.proof(args[2], g);
            }
            ("Exists.intro", 4) => {
                let w = self.math(args[2], 0);
                let d = self.domains(f, &args)[3];
                if let Some(b) = self.brief(args[3], 0) {
                    let gs = self.statement(d);
                    self.say(format!("Take ${w}$ as the witness: {gs} by {b}."));
                } else {
                    let gs = self.statement(d);
                    self.say(format!("Take ${w}$ as the witness. We must show that {gs}."));
                    self.proof(args[3], d);
                }
            }
            ("sorryAx", _) => {
                let g = self.statement(goal);
                self.say(format!(r"\textbf{{NOT PROVED:}} {g} was filled in by \texttt{{sorry}}."));
            }
            ("of_decide_eq_true", 2 | 3) => {
                let g = self.statement(goal);
                self.say(format!("Running the decision procedure for this statement (a finite computation) shows that {g}."));
            }
            ("of_decide_eq_true", _) => {
                // The computation proves a general statement, which is then applied.
                let general = self.statement(args[0]);
                let d = self.domains(f, &args);
                let mut facts = vec![];
                let mut objects = vec![];
                for (i, &a) in args.iter().enumerate().skip(3) {
                    if self.k.is_proof(a) {
                        facts.push(self.justify(a, d[i]));
                    } else {
                        objects.push(format!("${}$", self.math(a, 0)));
                    }
                }
                let g = self.statement(goal);
                let mut how = String::new();
                if !objects.is_empty() {
                    how += &format!(" to {}", and_list(&objects));
                }
                if !facts.is_empty() {
                    how += &format!(" using {}", and_list(&facts));
                }
                self.say(format!("A finite computation by the decision procedure shows that {general}. Applying this{how} gives {g}."));
            }
            ("dite" | "Decidable.byCases" | "Classical.byCases", 4 | 5) => {
                let d = self.domains(f, &args);
                let n = args.len();
                let (t, e2) = (n - 2, n - 1);
                self.say("We distinguish two cases.".into());
                for (label, i) in [("Case 1", t), ("Case 2", e2)] {
                    let mark = self.mark();
                    self.say(format!(r"\emph{{{label}.}}"));
                    self.indent();
                    self.proof(args[i], d[i]);
                    self.dedent();
                    self.release(mark);
                }
            }
            ("Decidable.byContradiction" | "Classical.byContradiction", 2 | 3) => {
                let d = self.domains(f, &args);
                let i = args.len() - 1;
                if let Some(a) = self.automation(args[i]) {
                    let used = self.hypotheses_in(e);
                    let gs = self.statement(goal);
                    let from = if used.is_empty() { String::new() } else { format!(" from {}", and_list(&used)) };
                    return self.say(format!("By {a}, {gs} follows{from}."));
                }
                self.say("We argue by contradiction.".into());
                self.proof(args[i], d[i]);
            }
            ("Eq.ndrec" | "Eq.rec" | "Eq.subst", 6) => {
                let d = self.domains(f, &args);
                let (from, eq) = if name == "Eq.subst" { (5, 4) } else { (3, 5) };
                let h = self.justify(args[eq], d[eq]);
                let fact = self.justify(args[from], d[from]);
                let eqs = self.statement(d[eq]);
                let g = self.statement(goal);
                if h == "definition" || h == "reflexivity" {
                    self.say(format!("By {fact} and the definitions, we obtain {g}."));
                } else if {
                    let mark = self.mark();
                    let known = self.statement(d[from]);
                    self.release(mark);
                    known == g
                } {
                    self.say(format!("Since {eqs} by {h}, the two sides may be treated as the same object, and {fact} then gives {g}."));
                } else if fact == "definition" || fact == "reflexivity" {
                    self.say(format!("Since {eqs} by {h}, we obtain {g}."));
                } else {
                    self.say(format!("Substituting equals in {fact}, using {eqs} from {h}, we obtain {g}."));
                }
            }
            ("False.elim", k) if k >= 2 => {
                // Anything beyond the proof of a contradiction only feeds the impossible case.
                let t = self.type_of(args[1]);
                let h = self.justify(args[1], t);
                self.say(format!("From {h} we reach a contradiction, which proves the claim."));
            }
            ("absurd", 4) => {
                let h = self.justify(args[2], args[0]);
                let d = self.domains(f, &args)[3];
                let nh = self.justify(args[3], d);
                let a = self.statement(args[0]);
                self.say(format!("Now {a} holds by {h} and fails by {nh}. This contradiction proves the claim."));
            }
            _ => {
                if self.eliminator(f, &name, &args, goal) {
                    return;
                }
                if name.ends_with(".brecOn") && self.brec(&name, &args, goal) {
                    return;
                }
                self.generic(e, f, &args, goal)
            }
        }
    }

    fn equational(&mut self, e: E, goal: E) {
        if self.unjoinable.contains(&e) {
            let (f, args) = self.k.env.spine(e);
            return self.generic(e, f, &args, goal);
        }
        match self.chain(e, 0) {
            Some(c) => {
                let ends = (c.0, c.1.last().map_or(c.0, |s| s.1));
                let shown = self.show_chain(c);
                if shown {
                    if let Some((_, l, r)) = self.relation(goal) {
                        let direct = (self.same_text(ends.0, l) && self.same_text(ends.1, r)) || (self.same_text(ends.0, r) && self.same_text(ends.1, l));
                        if !direct {
                            let g = self.statement(goal);
                            self.say(format!("By the definitions, this says that {g}."));
                        }
                    }
                }
                if !shown {
                    let g = self.statement(goal);
                    self.say(format!("Here {g} holds by definition."));
                } else if self.relation(goal).is_none() {
                    let g = self.statement(goal);
                    self.say(format!("This shows that {g}."));
                }
            }
            None => {
                let (f, args) = self.k.env.spine(e);
                self.generic(e, f, &args, goal)
            }
        }
    }

    fn by_automation(&mut self, how: &str, args: &[E], goal: E) {
        let facts: Vec<E> = args.iter().copied().filter(|&a| self.k.is_proof(a)).collect();
        let mut used = vec![];
        for p in facts {
            let t = self.type_of(p);
            used.push(self.justify(p, t));
        }
        let g = self.statement(goal);
        if used.is_empty() {
            self.say(format!("By {how}, {g}."));
        } else {
            if self.name_of(goal) == Some("False") {
                self.say(format!("By {how}, {} are contradictory.", and_list(&used)));
            } else {
                self.say(format!("By {how}, it follows from {} that {g}.", and_list(&used)));
            }
        }
    }

    /// Any other application: modus ponens and universal instantiation.
    fn generic(&mut self, e: E, f: E, args: &[E], goal: E) {
        let g = self.statement(goal);
        if let Some(b) = self.brief(e, 0) {
            self.say(format!("By {b}, {g}."));
            return;
        }
        let domains = self.domains(f, args);
        let (explicit, _) = self.split_args(f, args);
        let rule = match self.brief(f, 0) {
            Some(r) => r,
            None => {
                let t = self.type_of(f);
                self.justify(f, t)
            }
        };
        let (mut objects, mut facts) = (vec![], vec![]);
        for (i, &a) in args.iter().enumerate() {
            if self.k.is_proof(a) {
                facts.push(self.justify(a, domains[i]));
            } else if explicit.contains(&a) && !self.is_recursion_bundle(a) {
                objects.push(format!("${}$", self.math(a, 0)));
            }
        }
        let mut s = format!("By {rule}");
        if !objects.is_empty() {
            s += &format!(" (applied to {})", and_list(&objects));
        }
        if !facts.is_empty() {
            s += &format!(", using {}", and_list(&facts));
        }
        // The fact obtained may match the goal only after unfolding definitions.
        let got = self.type_of(e);
        let got = self.hb(got);
        let got = if self.k.env.same(got, goal) {
            g.clone()
        } else {
            let mark = self.mark();
            let got = self.statement(got);
            self.release(mark);
            got
        };
        if got != g && !got.contains(r"\mathsf{E}") {
            self.say(format!("{s}, we obtain {got}; by the definitions, this says that {g}."));
        } else {
            self.say(format!("{s}, we obtain {g}."));
        }
    }

    // ---- induction and cases ----

    fn brec(&mut self, name: &str, args: &[E], goal: E) -> bool {
        let Some((body, major)) = self.brec_body(name, args) else { return false };
        let Term::Lam(nm, ty, b, _) = *self.k.env.t(body) else { return false };
        let x = self.math(args[major], 0);
        let g = self.statement(goal);
        self.say(format!("We prove that {g} by induction on ${x}$: the statement may be assumed for all structurally smaller values."));
        if matches!(self.name_of(goal), Some("And" | "PProd")) {
            self.say("All parts of this statement are proved at once, so for smaller values any part may be used.".into());
        }
        let (_, _, b) = self.open(nm, ty, b, None);
        let b = self.k.beta(b, &args[major + 2..]);
        self.proof(b, goal);
        true
    }

    /// For `T.brecOn motive indices major F`: the body of `F` (still expecting the
    /// recursive hypotheses) and the position of the major argument.
    pub fn brec_body(&mut self, name: &str, args: &[E]) -> Option<(E, usize)> {
        let t = self.k.env.lookup_name(name.strip_suffix(".brecOn")?)?;
        let (params, indices) = match self.k.env.decls.get(&t)?.kind {
            Kind::Induct { params, indices, .. } => (params as usize, indices as usize),
            _ => return None,
        };
        let major = params + 1 + indices;
        if args.len() < major + 2 {
            return None;
        }
        let mut body = args[major + 1];
        if let Term::Const(c, us) = *self.k.env.t(body) {
            body = self.k.unfold(c, us).unwrap_or(body);
        }
        Some((self.k.beta(body, &args[params + 1..=major]), major))
    }

    /// (position of the major premise, of the first minor premise, end, has induction hypotheses)
    pub fn elim_shape(&mut self, name: &str) -> Option<(N, Vec<N>, usize, usize, usize, bool)> {
        let (ind, style) = [(".casesOn", "cases"), (".casesAuxOn", "cases"), (".recOn", "recOn"), (".recAux", "recAux"), (".rec", "rec")]
            .iter()
            .find_map(|(s, k)| name.strip_suffix(s).map(|p| (p, *k)))?;
        let t = self.k.env.lookup_name(ind)?;
        let (params, indices, ctors) = match &self.k.env.decls.get(&t)?.kind {
            Kind::Induct { params, indices, ctors } => (*params as usize, *indices as usize, ctors.clone()),
            _ => return None,
        };
        let nc = ctors.len();
        let (major, first, end) = match style {
            "cases" | "recOn" => (params + 1 + indices, params + 2 + indices, params + 2 + indices + nc),
            "recAux" => (1 + nc, 1, 2 + nc),
            _ => (params + 1 + nc + indices, params + 1, params + 2 + nc + indices),
        };
        Some((t, ctors, major, first, end, style != "cases"))
    }

    /// Introduce one variable of a branch, whether it is written as a lambda or not.
    /// Returns the variable, its type, the rest of the branch and the remaining goal.
    pub fn intro(&mut self, minor: E, want: E) -> Option<(E, E, E, E)> {
        let pi = self.as_pi(want);
        let Term::Pi(pn, dom, gbody, _) = *self.k.env.t(pi) else { return None };
        let (n, body) = match *self.k.env.t(minor) {
            Term::Lam(n, _, b, _) => (n, Some(b)),
            _ => (pn, None),
        };
        let ty = self.hb(dom);
        let name = self.fresh(n, ty);
        let x = self.k.fvar(name, ty, None);
        let rest = match body {
            Some(b) => self.k.env.inst(b, x),
            None => self.k.env.mk(Term::App(minor, x)),
        };
        let want = self.k.env.inst(gbody, x);
        Some((x, ty, rest, want))
    }

    /// The constructor written as a pattern: 0, k+1, h :: t, node(l, r).
    pub fn pattern(&mut self, ctor: N, vars: &[String]) -> String {
        let name = self.k.env.n(ctor).to_string();
        match (name.as_str(), vars) {
            ("Nat.zero", []) => "0".into(),
            ("Nat.succ", [k]) => {
                // 0 + 1 is written 1, and n + 1 + 1 is written n + 2.
                let (base, add) = match k.rsplit_once(" + ") {
                    Some((b, a)) => (Some(b), a.parse::<u64>().ok()),
                    None => (None, None),
                };
                match (k.parse::<u64>(), base, add) {
                    (Ok(v), _, _) => (v + 1).to_string(),
                    (_, Some(b), Some(a)) => format!("{b} + {}", a + 1),
                    _ => format!("{k} + 1"),
                }
            }
            ("List.nil", []) => r"[\,]".into(),
            ("List.cons", [h, t]) => format!("{h} :: {t}"),
            ("Bool.true", []) => r"\mathrm{true}".into(),
            ("Bool.false", []) => r"\mathrm{false}".into(),
            ("Prod.mk" | "PSigma.mk" | "Sigma.mk", [a, b]) => format!("({a}, {b})"),
            _ => {
                let s = self.symbol(ctor);
                if vars.is_empty() { s } else { format!("{s}({})", vars.join(r",\allowbreak ")) }
            }
        }
    }

    /// (number of constructor fields, how many of them are recursive)
    fn ctor_shape(&mut self, ctor: N, ind: N) -> (usize, usize) {
        let (ty, params) = match self.k.env.decls.get(&ctor) {
            Some(d) => match d.kind {
                Kind::Ctor { params } => (d.ty, params),
                _ => return (0, 0),
            },
            None => return (0, 0),
        };
        let mut t = ty;
        let (mut i, mut fields, mut rec) = (0, 0, 0);
        while let Term::Pi(_, dom, body, _) = *self.k.env.t(t) {
            if i >= params {
                fields += 1;
                let mut d = dom;
                while let Term::Pi(_, _, b, _) = *self.k.env.t(d) {
                    d = b;
                }
                if self.k.env.head_const(d) == Some(ind) {
                    rec += 1;
                }
            }
            i += 1;
            t = body;
        }
        (fields, rec)
    }

    /// The extra arguments of an eliminator are hypotheses generalised over the cases:
    /// inside a case their statements are specialised to the constructor at hand.
    pub fn specialise(&mut self, extra: &[E], mut minor: E, mut want: E, announce: bool) -> (E, E) {
        for &x in extra {
            let pi = self.as_pi(want);
            let Term::Pi(_, dom, gbody, _) = *self.k.env.t(pi) else { break };
            let dom = self.hb(dom);
            let old = self.type_of(x);
            let arg = match *self.k.env.t(x) {
                Term::FVar(i) if !self.k.env.same(old, dom) => {
                    let name = self.k.locals[i as usize].name.clone();
                    let new = self.k.fvar(name, dom, None);
                    if let (Some((ih, f)), Some(j)) = (self.rec.clone(), self.fvar_id(new)) {
                        if ih == i {
                            self.rec = Some((j, f));
                        }
                    }
                    if announce && !self.is_below(dom) && self.k.is_prop(dom) {
                        let d = self.statement(dom);
                        let t = self.tag(new);
                        self.say(format!("In this case the hypothesis reads {d}~({t})."));
                    }
                    new
                }
                _ => x,
            };
            want = self.k.env.inst(gbody, arg);
            minor = self.k.beta(minor, &[arg]);
        }
        (minor, want)
    }

    /// The shape Lean gives to a pattern match on a proof that no constructor can have produced:
    /// equations between the indices are passed along (as `rfl`), and every branch refutes its own.
    fn impossible(&mut self, args: &[E], major: usize, first: usize, ctors: usize, end: usize) -> bool {
        if end >= args.len() || ctors == 0 || !self.k.is_proof(args[major]) {
            return false;
        }
        let refl = |t: &Tr, a: E| t.k.env.head_const(a).is_some_and(|c| matches!(t.k.env.n(c), "Eq.refl" | "HEq.refl" | "HEq.rfl" | "rfl"));
        if !args[end..].iter().all(|&a| refl(self, a)) {
            return false;
        }
        (0..ctors).all(|i| {
            let mut b = args[first + i];
            while let Term::Lam(_, _, body, _) = *self.k.env.t(b) {
                b = body;
            }
            let (mut todo, mut seen) = (vec![b], HashSet::new());
            while let Some(e) = todo.pop() {
                if !seen.insert(e) {
                    continue;
                }
                match *self.k.env.t(e) {
                    Term::Const(c, _) => {
                        let s = self.k.env.n(c);
                        if s.contains("noConfusion") || s.ends_with("_ne_zero") || s.ends_with("zero_ne_one") {
                            return true;
                        }
                    }
                    Term::App(f, a) => todo.extend([f, a]),
                    Term::Lam(_, t, b, _) => todo.extend([t, b]),
                    _ => {}
                }
            }
            false
        })
    }

    /// Recursors, `casesOn` and friends.
    fn eliminator(&mut self, f: E, name: &str, args: &[E], goal: E) -> bool {
        if name == "Or.elim" && args.len() == 6 {
            let d = self.domains(f, args);
            let h = self.justify(args[3], d[3]);
            self.say(format!("We consider the two alternatives given by {h}."));
            for i in [4, 5] {
                self.case_of_alternative(i - 3, args[i], d[i]);
            }
            return true;
        }
        if name == "Exists.elim" && args.len() == 5 {
            let d = self.domains(f, args);
            let h = self.justify(args[3], d[3]);
            self.choose(&h, args[4], d[4], &[]);
            return true;
        }
        let Some((t, ctors, major, first, end, has_ih)) = self.elim_shape(name) else { return false };
        if args.len() < end {
            return false;
        }
        if self.impossible(args, major, first, ctors.len(), end) {
            let ty = self.type_of(args[major]);
            let h = self.justify(args[major], ty);
            let g = self.statement(goal);
            self.say(format!("None of the rules that could produce {h} has a conclusion of this form, so {h} cannot hold. Hence this case cannot occur, and {g} follows."));
            return true;
        }
        let ind_name = self.k.env.n(t).to_string();
        let domains = self.domains(f, args);
        let major_e = args[major];
        let proof_subject = self.k.is_proof(major_e);
        let proving = self.k.is_prop(goal);
        let subject = if proof_subject { self.justify(major_e, domains[major]) } else { format!("${}$", self.math(major_e, 0)) };
        let extra = &args[end..];
        let user = self.user.contains(&t);
        match (ind_name.as_str(), ctors.len()) {
            (_, 0) if !user => {
                self.say(format!("This case is impossible, by {subject}."));
                return true;
            }
            ("And", 1) if !user => {
                let mut minor = args[first];
                let mut want = domains[first];
                let mut got = vec![];
                for _ in 0..2 {
                    let Some((x, ty, rest, w)) = self.intro(minor, want) else { break };
                    let s = self.statement(ty);
                    let tag = self.tag(x);
                    got.push(format!("{s}~({tag})"));
                    minor = rest;
                    want = w;
                }
                self.say(format!("From {subject} we obtain {}.", and_list(&got)));
                let (minor, want) = self.specialise(extra, minor, want, true);
                self.proof(minor, want);
                return true;
            }
            ("Exists", 1) if !user => {
                self.choose(&subject, args[first], domains[first], extra);
                return true;
            }
            ("Or", 2) if !user && extra.is_empty() => {
                self.say(format!("We consider the two alternatives given by {subject}."));
                for i in 0..2 {
                    self.case_of_alternative(i + 1, args[first + i], domains[first + i]);
                }
                return true;
            }
            _ => {}
        }
        let induction = has_ih && ctors.iter().any(|&c| self.ctor_shape(c, t).1 > 0);
        let nc = ctors.len();
        let g = if proving { self.statement(goal) } else { String::new() };
        if nc > 1 || induction {
            let how = if induction { "by induction on" } else { "by distinguishing cases on" };
            let on = if proof_subject { format!("the derivation of {subject}") } else { subject.clone() };
            if proving {
                self.say(format!("We prove that {g} {how} {on}."));
            } else {
                self.say(format!("We define the value {how} {on}."));
            }
        }
        for (ci, &ctor) in ctors.iter().enumerate() {
            let mark = self.mark();
            let saved_rec = self.rec.clone();
            let (fields, rec_fields) = self.ctor_shape(ctor, t);
            let ihs = if has_ih { rec_fields } else { 0 };
            let mut minor = args[first + ci];
            let mut want = domains[first + ci];
            let (mut vars, mut notes) = (vec![], vec![]);
            for i in 0..fields + ihs {
                let Some((x, ty, rest, w)) = self.intro(minor, want) else { break };
                minor = rest;
                want = w;
                let prop = self.k.is_prop(ty);
                if i < fields {
                    let v = self.fvar_id(x).map(|j| ident(&self.k.locals[j as usize].name)).unwrap_or_default();
                    vars.push(v);
                    if prop {
                        let s = self.statement(ty);
                        let tag = self.tag(x);
                        notes.push(format!("Here {s}~({tag})."));
                    }
                } else if prop && !self.is_below(ty) {
                    let s = self.statement(ty);
                    let tag = self.tag(x);
                    notes.push(format!("Induction hypothesis: {s}~({tag})."));
                }
            }
            let pat = self.pattern(ctor, &vars);
            let what = match (ind_name.as_str(), ci) {
                ("Nat.le", 0) => "the two sides of the inequality are equal".to_string(),
                ("Nat.le", _) => "the right-hand side is a successor, $m' + 1$, of a number $m'$ satisfying the inequality".to_string(),
                _ if proof_subject => format!("rule ${pat}$"),
                _ => format!("{} $= {pat}$", subject),
            };
            if nc == 1 && !induction {
                let types = if proof_subject { format!("We unpack {subject} as ${pat}$.") } else { format!("Write {subject} $= {pat}$.") };
                self.say(types);
            } else {
                let label = match (induction, rec_fields) {
                    (true, 0) => "Base case",
                    (true, _) => "Inductive step",
                    _ => "Case",
                };
                self.say(format!(r"\emph{{{label}}}: {what}."));
                self.indent();
            }
            for n in notes {
                self.say(n);
            }
            let (minor, want) = self.specialise(extra, minor, want, true);
            let want = self.hb(want);
            if proving && nc > 1 {
                let w = self.statement(want);
                self.say(format!("We must show that {w}."));
            }
            self.proof(minor, want);
            if !(nc == 1 && !induction) {
                self.dedent();
            }
            self.release(mark);
            self.rec = saved_rec;
        }
        true
    }

    fn case_of_alternative(&mut self, number: usize, branch: E, want: E) {
        let mark = self.mark();
        match self.intro(branch, want) {
            Some((x, ty, rest, w)) => {
                let s = self.statement(ty);
                let tag = self.tag(x);
                self.say(format!(r"\emph{{Case {number}}}: {s}~({tag})."));
                self.indent();
                self.proof(rest, w);
            }
            None => {
                self.say(format!(r"\emph{{Case {number}}}."));
                self.indent();
                self.proof(branch, want);
            }
        }
        self.dedent();
        self.release(mark);
    }

    /// Existential elimination: "choose w such that P(w)".
    fn choose(&mut self, from: &str, branch: E, want: E, extra: &[E]) {
        let Some((w, wty, rest, want)) = self.intro(branch, want) else { return };
        let set = self.math(wty, 0);
        let name = self.fvar_id(w).map(|j| ident(&self.k.locals[j as usize].name)).unwrap_or_default();
        let Some((h, hty, rest, want)) = self.intro(rest, want) else { return };
        let s = self.statement(hty);
        let tag = self.tag(h);
        self.say(format!(r"By {from}, we may choose ${name} \in {set}$ such that {s}~({tag})."));
        let (rest, want) = self.specialise(extra, rest, want, true);
        self.proof(rest, want);
    }
}
