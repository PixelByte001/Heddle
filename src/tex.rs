//! Formulas: kernel terms written as ordinary mathematical notation.

use crate::env::*;
use crate::kernel::Kernel;
use crate::latex::{ident, math_escape};
use std::collections::{HashMap, HashSet};

pub struct Tr {
    pub k: Kernel,
    /// Declarations written by the author of the file (everything else is "the library").
    pub user: HashSet<N>,
    /// Last name components carried by more than one of the user\'s constants.
    pub ambiguous: HashSet<String>,
    /// Declarations stated in this document.
    pub here: HashSet<N>,
    /// The symbol chosen for each constant, and who owns each symbol.
    pub symbol_of: HashMap<N, String>,
    symbol_owner: HashMap<String, N>,
    /// Results referred to, in order of first use (the appendix).
    pub cites: Vec<N>,
    cited: HashSet<N>,
    pub out: Vec<String>,
    pub depth_ind: usize,
    pub tags: HashMap<u32, u32>,
    pub next_tag: u32,
    scope: Vec<String>,
    nest: u32,
    /// Expressions too long to write in place, and the names given to them.
    abbrev_of: HashMap<E, String>,
    abbrev_count: u32,
    /// Definitions of abbreviations that still have to be written.
    pub pending: Vec<String>,
    pub show_transport: bool,
    /// Proofs that are to be cited whole, not split into steps.
    pub unjoinable: HashSet<E>,
    /// Proofs already written out: term -> (line that can receive a label, goal, label).
    pub proved: HashMap<E, (usize, E, Option<u32>)>,
    /// Inside a recursive definition: the variable standing for recursive calls, and the function's symbol.
    pub rec: Option<(u32, String)>,
    pub rec_name: Option<String>,
    pub expand_automation: bool,
}

/// A subexpression that would print longer than about this many characters gets a name of
/// its own. Nothing is ever left out: the name is defined next to where it is used.
const ABBREVIATE_AT: usize = 300;

/// Roughly how many symbols a piece of LaTeX prints: commands count once, grouping not at all.
fn visible_length(s: &str) -> usize {
    let mut n = 0;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let mut name = String::new();
                while let Some(&d) = chars.peek().filter(|d| d.is_ascii_alphabetic()) {
                    name.push(d);
                    chars.next();
                }
                if name.is_empty() {
                    chars.next();
                }
                // These only choose a font or allow a line break.
                if !matches!(name.as_str(), "operatorname" | "mathsf" | "mathit" | "mathrm" | "allowbreak" | "text") {
                    n += 1;
                }
            }
            '{' | '}' | '_' | '^' | ' ' => {}
            _ => n += 1,
        }
    }
    n
}

fn paren(s: String, mine: u8, ctx: u8) -> String {
    if mine < ctx { format!(r"({s})") } else { s }
}

/// A brace over alternatives (value, condition). `cases` cannot break lines, so long
/// alternatives are set in two columns that wrap.
fn braces(rows: &[(String, String)]) -> String {
    let long = rows.iter().any(|(a, b)| visible_length(a) + visible_length(b) > 60);
    let line: Vec<String> = rows.iter().map(|(a, b)| if long { format!("${a}$ & ${b}$") } else { format!("{a} & {b}") }).collect();
    let line = line.join(r" \\ ");
    if long {
        format!(r"\left\{{\begin{{array}}{{@{{}}p{{0.50\linewidth}}@{{\quad}}p{{0.28\linewidth}}@{{}}}} {line} \end{{array}}\right.")
    } else {
        format!(r"\begin{{cases}} {line} \end{{cases}}")
    }
}

/// A string literal in quotation marks, broken into pieces so that lines can wrap.
fn quoted(s: &str) -> String {
    let shown = s.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t");
    // A character the fonts lack is written as an escape. Since real backslashes are
    // doubled above, an escape cannot be confused with text that is in the string.
    let shown: Vec<char> = shown
        .chars()
        .flat_map(|c| {
            if crate::latex::text_escape(&c.to_string()).contains("[U+") {
                format!("\\u{{{:04X}}}", c as u32).chars().collect()
            } else {
                vec![c]
            }
        })
        .collect();
    let mut pieces: Vec<String> = shown.chunks(24).map(|c| crate::latex::text_escape(&c.iter().collect::<String>())).collect();
    if pieces.is_empty() {
        pieces.push(String::new());
    }
    pieces[0].insert_str(0, r"\textquotedbl{}");
    let last = pieces.len() - 1;
    pieces[last].push_str(r"\textquotedbl{}");
    pieces.iter().map(|p| format!(r"\texttt{{{p}}}")).collect::<Vec<_>>().join(r"\allowbreak ")
}

fn is_decision(name: Option<&str>) -> bool {
    matches!(name, Some("Decidable.isTrue" | "Decidable.isFalse"))
}

/// Very long numerals may be broken across lines.
fn break_digits(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    c.chunks(30).map(|p| p.iter().collect::<String>()).collect::<Vec<_>>().join(r"\allowbreak ")
}

pub fn clean_binder(raw: &str) -> String {
    let base = raw.split("._@").next().unwrap_or("").trim_start_matches('«').trim_end_matches('»');
    if base.is_empty() || base.starts_with('_') || base.contains("._") || base == "[anonymous]" { String::new() } else { base.to_string() }
}

pub fn last_component(s: &str) -> &str {
    if s.ends_with('»') {
        return s;
    }
    s.rsplit('.').next().unwrap_or(s)
}

impl Tr {
    pub fn new(env: Env, user: HashSet<N>, expand_automation: bool) -> Tr {
        let (mut once, mut ambiguous) = (HashSet::new(), HashSet::new());
        for &u in &user {
            let name = last_component(env.n(u)).to_string();
            if !once.insert(name.clone()) {
                ambiguous.insert(name);
            }
        }
        Tr {
            ambiguous,
            k: Kernel::new(env),
            user,
            here: HashSet::new(),
            symbol_of: HashMap::new(),
            symbol_owner: HashMap::new(),
            cites: vec![],
            cited: HashSet::new(),
            out: vec![],
            depth_ind: 0,
            tags: HashMap::new(),
            next_tag: 0,
            scope: vec![],
            nest: 0,
            abbrev_of: HashMap::new(),
            abbrev_count: 0,
            pending: vec![],
            show_transport: false,
            unjoinable: HashSet::new(),
            proved: HashMap::new(),
            rec: None,
            rec_name: None,
            expand_automation,
        }
    }
    pub fn reset(&mut self) {
        self.k.reset();
        self.out.clear();
        self.depth_ind = 0;
        self.tags.clear();
        self.next_tag = 0;
        self.scope.clear();
        self.nest = 0;
        self.abbrev_of.clear();
        self.abbrev_count = 0;
        self.pending.clear();
        self.show_transport = false;
        self.unjoinable.clear();
        self.proved.clear();
        self.rec = None;
        self.rec_name = None;
    }

    /// Forget what the previous document cited and named.
    pub fn new_document(&mut self, here: HashSet<N>) {
        self.here = here;
        self.cites.clear();
        self.cited.clear();
        self.symbol_of.clear();
        self.symbol_owner.clear();
    }

    // ---- variables ----

    pub fn fresh(&mut self, raw: N, ty: E) -> String {
        let mut base = clean_binder(self.k.env.n(raw));
        if base.is_empty() {
            base = if self.k.is_prop(ty) { "h".into() } else { "x".into() };
        }
        let mut name = base.clone();
        let mut i = 1;
        while self.scope.contains(&name) {
            name = if i <= 2 { format!("{base}{}", "'".repeat(i)) } else { format!("{base}_{i}") };
            i += 1;
        }
        self.scope.push(name.clone());
        name
    }
    pub fn mark(&self) -> usize {
        self.scope.len()
    }
    pub fn release(&mut self, mark: usize) {
        self.scope.truncate(mark);
    }
    pub fn open(&mut self, n: N, ty: E, body: E, value: Option<E>) -> (E, String, E) {
        let name = self.fresh(n, ty);
        let x = self.k.fvar(name.clone(), ty, value);
        let b = self.k.env.inst(body, x);
        (x, name, b)
    }
    pub fn fvar_id(&self, x: E) -> Option<u32> {
        match *self.k.env.t(x) {
            Term::FVar(i) => Some(i),
            _ => None,
        }
    }
    pub fn var(&self, i: u32) -> String {
        match self.tags.get(&i) {
            Some(t) => format!(r"\text{{({t})}}"),
            None => ident(&self.k.locals[i as usize].name),
        }
    }
    /// Give the hypothesis `x` an equation number.
    pub fn tag(&mut self, x: E) -> u32 {
        self.next_tag += 1;
        if let Some(i) = self.fvar_id(x) {
            self.tags.insert(i, self.next_tag);
        }
        self.next_tag
    }

    // ---- constants ----

    /// A symbol for a constant that no other constant in the document shares.
    pub fn symbol(&mut self, n: N) -> String {
        if let Some(s) = self.symbol_of.get(&n) {
            return s.clone();
        }
        let full = self.k.env.n(n).replace(['«', '»'], "");
        let parts: Vec<&str> = full.split('.').collect();
        let shared_name = self.user.contains(&n) && self.ambiguous.contains(parts[parts.len() - 1]);
        let mut take = if shared_name && parts.len() > 1 { 2 } else { 1 };
        let symbol = loop {
            let last = parts[parts.len() - 1];
            let base = if last.chars().count() == 1 { math_escape(last) } else { format!(r"\operatorname{{{}}}", math_escape(last)) };
            let s = if take == 1 { base } else { format!(r"{{{base}}}_{{\mathsf{{{}}}}}", math_escape(&parts[parts.len() - take..parts.len() - 1].join("."))) };
            match self.symbol_owner.get(&s) {
                Some(&o) if o != n && take < parts.len() => take += 1,
                Some(&o) if o != n => break format!("{{{s}}}_{{({n})}}"),
                _ => break s,
            }
        };
        self.symbol_owner.insert(symbol.clone(), n);
        self.symbol_of.insert(n, symbol.clone());
        symbol
    }

    pub fn is_theorem(&mut self, n: N) -> bool {
        match self.k.env.decls.get(&n) {
            Some(d) if matches!(d.kind, Kind::Thm(_) | Kind::Axiom) => {
                let ty = d.ty;
                self.k.is_prop(ty)
            }
            _ => false,
        }
    }
    /// How a theorem is referred to in running text.
    pub fn cite(&mut self, n: N) -> String {
        // Lean's equation lemmas say nothing beyond the definition.
        let full = self.k.env.n(n);
        let last = last_component(full);
        if last == "eq_def" || last == "eq_unfold" || last.strip_prefix("eq_").is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())) {
            if let Some(owner) = self.k.env.lookup_name(&full[..full.len() - last.len() - 1]) {
                if self.k.env.decls.get(&owner).is_some_and(|d| matches!(d.kind, Kind::Def(_))) {
                    let s = self.symbol(owner);
                    return match self.here.contains(&owner) {
                        true => format!(r"the definition of ${s}$ (Definition~\ref{{t:{owner}}})"),
                        false => format!("the definition of ${s}$"),
                    };
                }
            }
        }
        if self.here.contains(&n) {
            let word = match self.k.env.decls.get(&n).map(|d| (matches!(d.kind, Kind::Axiom), d.ty)) {
                Some((true, ty)) if self.k.is_prop(ty) => "Axiom",
                Some((_, ty)) if self.k.is_prop(ty) => "Theorem",
                _ => "Definition",
            };
            return format!(r"{word}~\ref{{t:{n}}}");
        }
        if let Some(owner) = self.owner_in_document(n) {
            let s = self.symbol(n);
            return format!(r"the rule ${s}$ (Definition~\ref{{t:{owner}}})");
        }
        self.cite_index(n);
        if let Some(f) = famous(self.k.env.n(n)) {
            return format!(r"{f} (Lemma~\ref{{l:{n}}})");
        }
        format!(r"Lemma~\ref{{l:{n}}}")
    }
    /// The user's type that a constructor belongs to.
    pub fn owner_in_document(&self, n: N) -> Option<N> {
        if !matches!(self.k.env.decls.get(&n)?.kind, Kind::Ctor { .. }) {
            return None;
        }
        let (owner, _) = self.k.env.n(n).rsplit_once('.')?;
        self.k.env.lookup_name(owner).filter(|o| self.here.contains(o))
    }
    /// The user's own constant, or a constructor or field of one.
    pub fn is_users(&self, n: N) -> bool {
        self.user.contains(&n) || self.k.env.n(n).rsplit_once('.').and_then(|(p, _)| self.k.env.lookup_name(p)).is_some_and(|p| self.user.contains(&p))
    }

    fn cite_index(&mut self, n: N) {
        if self.cited.insert(n) {
            self.cites.push(n);
        }
    }

    // ---- instances ----

    /// A user-written constant inside an instance changes what the symbol means: find it.
    pub fn odd_instance(&mut self, inst: E) -> Option<String> {
        let (mut todo, mut seen) = (vec![inst], HashSet::new());
        while let Some(e) = todo.pop() {
            if !seen.insert(e) {
                continue;
            }
            match *self.k.env.t(e) {
                Term::Const(c, _) if self.user.contains(&c) => return Some(math_escape(last_component(self.k.env.n(c)))),
                Term::App(f, a) => todo.extend([f, a]),
                Term::Lam(_, t, b, _) | Term::Pi(_, t, b, _) => todo.extend([t, b]),
                Term::Proj(_, _, x) => todo.push(x),
                _ => {}
            }
        }
        None
    }

    /// Splits arguments into explicit and instance arguments according to the head's type.
    pub fn split_args(&mut self, f: E, args: &[E]) -> (Vec<E>, Vec<E>) {
        let mut ty = self.k.infer(f).ok();
        let (mut explicit, mut inst) = (vec![], vec![]);
        for &a in args {
            let mut bi = Bi::Default;
            if let Some(t) = ty {
                let t = if matches!(self.k.env.t(t), Term::Pi(..)) { t } else { self.k.whnf(t) };
                if let Term::Pi(_, _, body, b) = *self.k.env.t(t) {
                    bi = b;
                    ty = Some(self.k.env.inst(body, a));
                } else {
                    ty = None;
                }
            }
            match bi {
                Bi::Default => explicit.push(a),
                Bi::Inst => inst.push(a),
                _ => {}
            }
        }
        (explicit, inst)
    }

    pub fn hb(&mut self, mut e: E) -> E {
        loop {
            let (f, args) = self.k.env.spine(e);
            if args.is_empty() || !matches!(self.k.env.t(f), Term::Lam(..)) {
                return e;
            }
            e = self.k.beta(f, &args);
        }
    }

    /// Renders `e`, naming it instead if the result is too long to sit inside a formula.
    fn named_if_long(&mut self, e: E, f: impl FnOnce(&mut Tr, E) -> String) -> String {
        let e = self.hb(e);
        if let Some(name) = self.abbrev_of.get(&e) {
            return name.clone();
        }
        let mark = self.mark();
        self.nest += 1;
        let s = f(self, e);
        self.nest -= 1;
        self.release(mark);
        let compound = matches!(self.k.env.t(e), Term::App(..) | Term::Lam(..) | Term::Pi(..) | Term::Let(..) | Term::Proj(..));
        // A wrapping brace is a box of its own: it gets a name rather than sit inside a formula.
        let boxed = s.contains(r"\begin{array}");
        if self.nest == 0 || !compound || visible_length(&s) <= ABBREVIATE_AT && !boxed {
            return s;
        }
        // The name is a function of the variables the expression depends on.
        // Proofs are left out: by proof irrelevance the value does not depend on them.
        let (mut todo, mut seen, mut vars) = (vec![e], HashSet::new(), vec![]);
        while let Some(x) = todo.pop() {
            if !seen.insert(x) {
                continue;
            }
            match *self.k.env.t(x) {
                Term::FVar(i) => vars.push(i),
                Term::App(f, a) => todo.extend([f, a]),
                Term::Lam(_, t, b, _) | Term::Pi(_, t, b, _) => todo.extend([t, b]),
                Term::Let(_, t, v, b) => todo.extend([t, v, b]),
                Term::Proj(_, _, y) => todo.push(y),
                _ => {}
            }
        }
        vars.sort_unstable();
        vars.retain(|&i| {
            let ty = self.k.locals[i as usize].ty;
            !self.k.is_prop(ty)
        });
        self.abbrev_count += 1;
        let mut name = format!(r"\mathsf{{E}}_{{{}}}", self.abbrev_count);
        if !vars.is_empty() {
            let args: Vec<String> = vars.iter().map(|&i| self.var(i)).collect();
            name = format!("{name}({})", args.join(r",\allowbreak "));
        }
        let rel = if self.k.is_prop(e) { r":\Longleftrightarrow" } else { ":=" };
        self.pending.push(format!("${name} {rel} {s}$"));
        self.abbrev_of.insert(e, name.clone());
        name
    }

    /// The abbreviations introduced since the last call, as a closing sentence.
    pub fn take_where(&mut self) -> String {
        if self.pending.is_empty() {
            return String::new();
        }
        let v: Vec<String> = std::mem::take(&mut self.pending);
        format!("\n\\par Here {}.", v.join(",\\par and "))
    }

    /// Any term as math. `ctx` is the binding strength of the surrounding operator.
    pub fn math(&mut self, e: E, ctx: u8) -> String {
        self.named_if_long(e, |t, e| t.math_inner(e, ctx))
    }

    fn math_inner(&mut self, e: E, ctx: u8) -> String {
        match *self.k.env.t(e) {
            Term::BVar(i) => format!(r"\#{i}"),
            Term::FVar(i) => self.var(i),
            Term::Nat(s) => break_digits(self.k.env.lit(s)),
            Term::Str(s) => quoted(self.k.env.lit(s)),
            Term::Sort(l) => self.sort(l),
            Term::Const(..) => self.application(e, ctx),
            Term::Lam(..) => {
                let mut binders = vec![];
                let mut b = e;
                while let Term::Lam(n, ty, body, _) = *self.k.env.t(b) {
                    let (_, name, rest) = self.open(n, ty, body, None);
                    binders.push(ident(&name));
                    b = rest;
                }
                let lhs = if binders.len() == 1 { binders.remove(0) } else { format!("({})", binders.join(r",\allowbreak ")) };
                let body = self.math(b, 1);
                paren(format!(r"{lhs} \mapsto {body}"), 0, ctx)
            }
            Term::Pi(n, ty, body, _) => {
                if self.k.is_prop(e) {
                    return self.logic(e, ctx);
                }
                let dependent = self.k.env.uses(body, 0, &mut HashSet::new());
                // A proposition as a domain is bracketed, so that it cannot be read as part of the product.
                let t = if self.k.is_prop(ty) { format!("({})", self.math(ty, 0)) } else { self.math(ty, 31) };
                let (_, name, b) = self.open(n, ty, body, None);
                let b = self.math(b, 30);
                let s = if dependent { format!(r"\prod_{{{} \in {t}}} {b}", ident(&name)) } else { format!(r"{t} \to {b}") };
                paren(s, 30, ctx)
            }
            Term::Let(n, ty, v, body) => {
                let vs = self.math(v, 1);
                let (_, name, b) = self.open(n, ty, body, Some(v));
                let b = self.math(b, 1);
                paren(format!(r"{b} \text{{ where }} {} := {vs}", ident(&name)), 0, ctx)
            }
            Term::Proj(s, i, x) => {
                if let Some(call) = self.recursive_call(e) {
                    return call;
                }
                let xs = self.math(x, 100);
                let sname = self.k.env.n(s).to_string();
                if matches!(sname.as_str(), "Prod" | "PProd" | "Sigma" | "PSigma" | "And") {
                    return format!(r"\pi_{{{}}}({xs})", i + 1);
                }
                let field = self.field_name(s, i);
                format!(r"{xs}.\mathsf{{{field}}}")
            }
            Term::App(..) => self.application(e, ctx),
        }
    }

    fn field_name(&mut self, s: N, i: u32) -> String {
        if let Some(Kind::Induct { ctors, params, .. }) = self.k.env.decls.get(&s).map(|d| &d.kind) {
            let (ctor, skip) = (ctors.first().copied(), *params + i);
            if let Some(mut t) = ctor.and_then(|c| self.k.env.decls.get(&c)).map(|d| d.ty) {
                for _ in 0..skip {
                    if let Term::Pi(_, _, b, _) = *self.k.env.t(t) {
                        t = b;
                    }
                }
                if let Term::Pi(n, ..) = *self.k.env.t(t) {
                    return math_escape(&clean_binder(self.k.env.n(n)));
                }
            }
        }
        (i + 1).to_string()
    }

    /// Inside a recursive definition, a projection from the `below` bundle is the value of
    /// the function at a smaller argument; which one is read off from its type.
    fn recursive_call(&mut self, e: E) -> Option<String> {
        let fname = self.rec_name.clone()?;
        let mut path = vec![];
        let mut root = e;
        while let Term::Proj(s, i, x) = *self.k.env.t(root) {
            path.push((s, i));
            root = x;
        }
        let Term::FVar(v) = *self.k.env.t(root) else { return None };
        let ty = self.k.locals[v as usize].ty;
        let (head, mut args) = self.k.env.spine(ty);
        let Term::Const(b, _) = *self.k.env.t(head) else { return None };
        let t = self.k.env.n(b).strip_suffix(".below")?.to_string();
        let t = self.k.env.lookup_name(&t)?;
        let Kind::Induct { params, .. } = self.k.env.decls.get(&t)?.kind else { return None };
        let motive_ty = self.k.infer(*args.get(params as usize)?).ok()?;
        let marker = self.k.fvar("rec".into(), motive_ty, None);
        args[params as usize] = marker;
        let new_ty = self.k.env.app(head, &args);
        let mut p = self.k.fvar("below".into(), new_ty, None);
        for &(s, i) in path.iter().rev() {
            p = self.k.env.mk(Term::Proj(s, i, p));
        }
        let t = self.k.infer(p).ok()?;
        let (h, a) = self.k.env.spine(t);
        if h != marker {
            return None;
        }
        let a: Vec<String> = a.iter().map(|&a| self.math(a, 0)).collect();
        Some(format!("{fname}({})", a.join(r",\allowbreak ")))
    }

    pub fn sort(&mut self, l: L) -> String {
        match self.k.env.levels[l as usize].clone() {
            Level::Zero => r"\mathsf{Prop}".into(),
            Level::Succ(p) => match self.level(p) {
                s if s == "0" => r"\mathsf{Type}".into(),
                s => format!(r"\mathsf{{Type}}_{{{}}}", math_escape(&s)),
            },
            _ => format!(r"\mathsf{{Sort}}_{{{}}}", math_escape(&self.level(l))),
        }
    }
    pub fn level(&self, mut l: L) -> String {
        let mut n = 0;
        while let Level::Succ(p) = self.k.env.levels[l as usize] {
            l = p;
            n += 1;
        }
        let base = match self.k.env.levels[l as usize] {
            Level::Zero => return n.to_string(),
            Level::Param(p) => self.k.env.n(p).to_string(),
            Level::Max(a, b) => format!("max({}, {})", self.level(a), self.level(b)),
            Level::IMax(a, b) => format!("imax({}, {})", self.level(a), self.level(b)),
            Level::Succ(_) => unreachable!(),
        };
        if n == 0 { base } else { format!("({base}+{n})") }
    }

    /// The number system a term lives in, when it is one with a standard name.
    fn number_type(&mut self, e: E) -> Option<&'static str> {
        let t = self.k.infer(e).ok()?;
        match self.k.env.t(t) {
            Term::Const(n, _) => match self.k.env.n(*n) {
                "Nat" => Some("Nat"),
                "Int" => Some("Int"),
                "Rat" => Some("Rat"),
                "Real" => Some("Real"),
                "Complex" => Some("Complex"),
                _ => None,
            },
            _ => None,
        }
    }
    /// A label for types whose arithmetic wraps around or rounds, so that `+` is not misread.
    fn machine_arithmetic(&mut self, e: E) -> Option<String> {
        let t = self.k.infer(e).ok()?;
        let (f, args) = self.k.env.spine(t);
        let c = self.k.env.head_const(f)?;
        if self.user.contains(&c) {
            return None;
        }
        let name = self.k.env.n(c).to_string();
        Some(match (name.as_str(), args.len()) {
            ("Fin", 1) => format!(r"\mathrm{{mod}}\,{}", self.math(args[0], 90)),
            ("BitVec", 1) => format!(r"\mathrm{{mod}}\,2^{{{}}}", self.math(args[0], 90)),
            ("UInt8" | "UInt16" | "UInt32" | "UInt64" | "USize" | "Int8" | "Int16" | "Int32" | "Int64" | "ISize" | "Float" | "Float32", 0) => format!(r"\mathsf{{{name}}}"),
            _ => return None,
        })
    }

    fn closed(&self, e: E, seen: &mut HashSet<E>) -> bool {
        if !seen.insert(e) {
            return true;
        }
        match *self.k.env.t(e) {
            Term::FVar(_) => false,
            Term::App(f, a) => self.closed(f, seen) && self.closed(a, seen),
            Term::Lam(_, t, b, _) | Term::Pi(_, t, b, _) => self.closed(t, seen) && self.closed(b, seen),
            _ => true,
        }
    }

    /// Standard notation for library constants. `x` holds the explicit arguments.
    fn notation(&mut self, name: &str, x: &[E], all: &[E], ctx: u8) -> Option<(String, usize)> {
        // (symbol, strength, right-associative, relation)
        let infix: Option<(&str, u8, bool, bool)> = match name {
            "HAdd.hAdd" | "Add.add" | "Nat.add" | "Int.add" => Some(("+", 65, false, false)),
            "HSub.hSub" | "Sub.sub" | "Nat.sub" | "Int.sub" => Some(("-", 65, false, false)),
            "HMul.hMul" | "Mul.mul" | "Nat.mul" | "Int.mul" | "HSMul.hSMul" | "SMul.smul" => Some((r"\cdot", 70, false, false)),
            "HMod.hMod" | "Mod.mod" | "Nat.mod" => Some((r"\bmod", 70, false, false)),
            "HAppend.hAppend" | "Append.append" | "List.append" => Some((r"\mathbin{+\!\!+}", 65, false, false)),
            "HOr.hOr" => Some((r"\mathbin{|}", 55, false, false)),
            "HAnd.hAnd" => Some((r"\mathbin{\&}", 60, false, false)),
            "HXor.hXor" => Some((r"\oplus", 58, false, false)),
            "HShiftLeft.hShiftLeft" => Some((r"\ll", 75, false, false)),
            "HShiftRight.hShiftRight" => Some((r"\gg", 75, false, false)),
            "Function.comp" => Some((r"\circ", 75, true, false)),
            "Union.union" => Some((r"\cup", 65, false, false)),
            "Inter.inter" => Some((r"\cap", 70, false, false)),
            "SDiff.sdiff" => Some((r"\setminus", 65, false, false)),
            "LT.lt" | "Nat.lt" | "Int.lt" => Some(("<", 50, false, true)),
            "LE.le" | "Nat.le" | "Int.le" => Some((r"\le", 50, false, true)),
            "GT.gt" => Some((">", 50, false, true)),
            "GE.ge" => Some((r"\ge", 50, false, true)),
            "Eq" => Some(("=", 50, false, true)),
            "HEq" => Some((r"\cong", 50, false, true)),
            "Ne" => Some((r"\ne", 50, false, true)),
            "Dvd.dvd" => Some((r"\mid", 50, false, true)),
            "HasSubset.Subset" => Some((r"\subseteq", 50, false, true)),
            "HasEquiv.Equiv" => Some((r"\approx", 50, false, true)),
            _ => None,
        };
        if let Some((mut sym, prec, right, rel)) = infix {
            // HEq has four arguments of which the outer two are compared.
            let (a, b) = if name == "HEq" { (*all.get(1)?, *all.get(3)?) } else { (*x.first()?, *x.get(1)?) };
            let used = if name == "HEq" { 0 } else { 2 };
            if matches!(name, "HSub.hSub" | "Sub.sub" | "Nat.sub") && self.number_type(a) == Some("Nat") {
                sym = r"\dotminus";
            }
            let marked;
            if !rel {
                if let Some(m) = self.machine_arithmetic(a) {
                    marked = format!(r"\mathbin{{{sym}_{{{m}}}}}");
                    sym = &marked;
                }
            }
            let (lp, rp) = if rel { (prec + 1, prec + 1) } else if right { (prec + 1, prec) } else { (prec, prec + 1) };
            let outer = self.show_transport;
            self.show_transport = name == "HEq";
            let (ls, rs) = (self.math(a, lp), self.math(b, rp));
            self.show_transport = outer;
            let mut s = format!("{ls} {sym} {rs}");
            if rel && self.closed(a, &mut HashSet::new()) && self.closed(b, &mut HashSet::new()) {
                let set = match self.number_type(a) {
                    Some("Nat") => Some(r"\mathbb{N}"),
                    Some("Int") => Some(r"\mathbb{Z}"),
                    Some("Real") => Some(r"\mathbb{R}"),
                    _ => None,
                };
                if let Some(set) = set {
                    s += &format!(r"\;(\text{{in }}{set})");
                }
            }
            return Some((paren(s, prec, ctx), if name == "HEq" { x.len() } else { used }));
        }
        let one = x.first().copied();
        let two = x.get(1).copied();
        Some(match (name, one, two) {
            ("HDiv.hDiv" | "Div.div", Some(a), Some(b)) if self.machine_arithmetic(a).is_some() => {
                let m = self.machine_arithmetic(a).unwrap_or_default();
                let (l, r) = (self.math(a, 70), self.math(b, 71));
                (paren(format!(r"{l} \mathbin{{/_{{{m}}}}} {r}"), 70, ctx), 2)
            }
            ("Neg.neg", Some(a), _) if self.machine_arithmetic(a).is_some() => {
                let m = self.machine_arithmetic(a).unwrap_or_default();
                let a = self.math(a, 76);
                (paren(format!(r"-_{{{m}}} {a}"), 75, ctx), 1)
            }
            ("HDiv.hDiv" | "Div.div" | "Nat.div" | "Int.div" | "Int.ediv", Some(a), Some(b)) => match self.number_type(a) {
                Some("Nat") => {
                    let (l, r) = (self.math(a, 0), self.math(b, 0));
                    (format!(r"\lfloor {l} / {r} \rfloor"), 2)
                }
                Some("Int") => {
                    let (l, r) = (self.math(a, 70), self.math(b, 71));
                    (paren(format!(r"{l} \operatorname{{div}} {r}"), 70, ctx), 2)
                }
                _ => {
                    let (l, r) = (self.math(a, 70), self.math(b, 71));
                    (paren(format!("{l} / {r}"), 70, ctx), 2)
                }
            },
            ("HPow.hPow" | "Pow.pow" | "Nat.pow" | "Monoid.npow", Some(a), Some(b)) => {
                let (a, b) = if name == "Monoid.npow" { (b, a) } else { (a, b) };
                let (l, r) = (self.math(a, 81), self.math(b, 0));
                (paren(format!("{{{l}}}^{{{r}}}"), 80, ctx), 2)
            }
            // Membership.mem takes the collection first and the element second.
            ("Membership.mem", Some(c), Some(a)) => {
                let (a, c) = (self.math(a, 51), self.math(c, 51));
                (paren(format!(r"{a} \in {c}"), 50, ctx), 2)
            }
            ("Neg.neg" | "Int.neg", Some(a), _) => {
                let a = self.math(a, 76);
                (paren(format!("-{a}"), 75, ctx), 1)
            }
            ("Inv.inv", Some(a), _) => {
                let a = self.math(a, 90);
                (format!("{{{a}}}^{{-1}}"), 1)
            }
            ("Nat.succ", Some(a), _) => {
                let a = self.math(a, 65);
                (paren(format!("{a} + 1"), 65, ctx), 1)
            }
            ("Nat.pred", Some(a), _) => {
                let a = self.math(a, 65);
                (paren(format!(r"{a} \dotminus 1"), 65, ctx), 1)
            }
            ("Nat.cast" | "Int.cast" | "Rat.cast" | "Int.ofNat" | "NatCast.natCast" | "IntCast.intCast" | "Complex.ofReal", Some(a), _) => {
                // The embedding between number systems is shown, since it matters for − and /.
                let target = match name {
                    "Int.ofNat" => r"\mathbb{Z}".to_string(),
                    "Complex.ofReal" => r"\mathbb{C}".to_string(),
                    _ => match all.first() {
                        Some(&r) if r != a => self.math(r, 0),
                        _ => r"\mathrm{cast}".to_string(),
                    },
                };
                let s = self.math(a, 100);
                (format!("{{{s}}}_{{{target}}}"), 1)
            }
            ("Nat.sqrt", Some(a), _) => (format!(r"\lfloor \sqrt{{{}}} \rfloor", self.math(a, 0)), 1),
            ("Real.sqrt", Some(a), _) => (format!(r"\sqrt{{{}}}", self.math(a, 0)), 1),
            ("Nat.factorial", Some(a), _) => (format!("{}!", self.math(a, 90)), 1),
            ("abs", Some(a), _) => (format!(r"\lvert {} \rvert", self.math(a, 0)), 1),
            ("List.length" | "Finset.card" | "Multiset.card", Some(a), _) => (format!(r"\lvert {} \rvert", self.math(a, 0)), 1),
            ("List.cons", Some(a), Some(b)) => {
                // Always bracket `++` against `::`, so that no precedence convention has to be assumed.
                let tail_is_cons = self.k.env.head_const(b).is_some_and(|c| self.k.env.n(c) == "List.cons");
                let (a, b) = (self.math(a, 66), self.math(b, if tail_is_cons { 60 } else { 66 }));
                (paren(format!("{a} :: {b}"), 60, ctx), 2)
            }
            ("Prod.mk" | "PSigma.mk" | "Sigma.mk", Some(a), Some(b)) => {
                let (a, b) = (self.math(a, 0), self.math(b, 0));
                (format!(r"({a},\allowbreak {b})"), 2)
            }
            ("Prod.fst" | "Sigma.fst" | "PSigma.fst", Some(a), _) => (format!(r"\pi_1({})", self.math(a, 0)), 1),
            ("Prod.snd" | "Sigma.snd" | "PSigma.snd", Some(a), _) => (format!(r"\pi_2({})", self.math(a, 0)), 1),
            ("Finset.sum" | "Finset.prod", Some(s), Some(f)) => {
                let set = self.math(s, 0);
                let op = if name == "Finset.sum" { r"\sum" } else { r"\prod" };
                let (v, body) = self.bound(f);
                (paren(format!(r"{op}_{{{v} \in {set}}} {body}"), 67, ctx), 2)
            }
            // The set of all elements is named by its type: "univ" alone does not say of what.
            ("Finset.univ" | "Set.univ", _, _) if !all.is_empty() => (self.math(all[0], ctx), 0),
            ("NeZero", Some(a), _) => {
                let a = self.math(a, 51);
                (paren(format!(r"{a} \ne 0"), 50, ctx), 1)
            }
            ("Finset.range", Some(n), _) => (format!(r"\{{0, \dots, {} - 1\}}", self.math(n, 65)), 1),
            ("setOf" | "Set.setOf", Some(p), _) => {
                let (v, body) = self.bound(p);
                (format!(r"\{{ {v} \mid {body} \}}"), 1)
            }
            ("Decidable.decide", Some(p), _) => (format!("[{}]", self.math(p, 0)), 1),
            ("ite", Some(c), Some(a)) if x.len() == 3 => {
                let (c, a, b) = (self.logic(c, 0), self.math(a, 0), self.math(x[2], 0));
                (braces(&[(a, format!(r"\text{{if }} {c}")), (b, r"\text{otherwise}".into())]), 3)
            }
            ("id", Some(a), _) if x.len() == 1 => (self.math(a, ctx), 1),
            // Inclusions of a subset into its ambient set: the element is the same.
            ("Fin.val" | "Subtype.val" | "List.attach", Some(a), _) if x.len() == 1 => (self.math(a, ctx), 1),
            ("Subtype.mk" | "Fin.mk", Some(a), _) => (self.math(a, ctx), x.len()),
            ("dite", Some(c), Some(a)) if x.len() == 3 => {
                let c = self.logic(c, 0);
                let (mut a, mut b) = (a, x[2]);
                for branch in [&mut a, &mut b] {
                    if let Term::Lam(n, ty, body, _) = *self.k.env.t(*branch) {
                        *branch = self.open(n, ty, body, None).2;
                    }
                }
                let (a, b) = (self.math(a, 0), self.math(b, 0));
                (braces(&[(a, format!(r"\text{{if }} {c}")), (b, r"\text{otherwise}".into())]), 3)
            }
            _ => return None,
        })
    }

    /// The bound variable and body of a function, inventing the variable if necessary.
    fn bound(&mut self, f: E) -> (String, String) {
        if let Term::Lam(n, ty, body, _) = *self.k.env.t(f) {
            let (_, name, b) = self.open(n, ty, body, None);
            let b = self.math(b, 67);
            (ident(&name), b)
        } else {
            let fs = self.math(f, 100);
            ("x".into(), format!("{fs}(x)"))
        }
    }

    fn application(&mut self, e: E, ctx: u8) -> String {
        let (f, args) = self.k.env.spine(e);
        if let Term::FVar(i) = *self.k.env.t(f) {
            if let Some((ih, fname)) = self.rec.clone() {
                if i == ih && !args.is_empty() {
                    let a = self.tuple(args[0]);
                    return format!("{fname}({a})");
                }
            }
        }
        if let Some(s) = self.cases_of(f, &args, 0) {
            return s;
        }
        // Transport along an equality does not change the value. Only beside ≅, where the
        // two types differ, does it need to be seen.
        if self.show_transport {
            if let Some(c) = self.k.env.head_const(f) {
                let at = match self.k.env.n(c) {
                    "Eq.rec" | "Eq.ndrec" | "Eq.ndrec_symm" | "cast" | "Eq.mp" | "Eq.mpr" if !self.user.contains(&c) => Some(3),
                    _ => None,
                };
                if let Some(&v) = at.and_then(|i| args.get(i)) {
                    let v = self.math(v, 0);
                    return format!(r"\operatorname{{cast}}({v})");
                }
            }
        }
        // (Transport is invisible from here on.)
        if let Some(c) = self.k.env.head_const(f) {
            let at = match self.k.env.n(c) {
                "Eq.rec" | "Eq.ndrec" | "Eq.ndrec_symm" if !self.user.contains(&c) => Some(3),
                "cast" | "Eq.mp" | "Eq.mpr" if !self.user.contains(&c) => Some(3),
                _ => None,
            };
            if let Some(&v) = at.and_then(|i| args.get(i)).filter(|_| !self.show_transport) {
                let skip = if matches!(self.k.env.n(c), "cast" | "Eq.mp" | "Eq.mpr") { 4 } else { 6 };
                // (The proof itself may be missing, when a branch is still waiting for it.)
                if args.len() + 1 >= skip {
                    let e = self.k.beta(v, &args[skip.min(args.len())..]);
                    return self.math(e, ctx);
                }
            }
        }
        let (explicit, inst) = self.split_args(f, &args);
        let head = match *self.k.env.t(f) {
            Term::Const(n, _) => Some(n),
            _ => None,
        };
        let mut fs = None;
        if let Some(n) = head {
            let name = self.k.env.n(n).to_string();
            if !self.user.contains(&n) {
                if let Some(s) = self.type_name(&name, &args, ctx) {
                    return s;
                }
                match (name.as_str(), args.len()) {
                    ("And" | "Or" | "Iff", 2) | ("Not", 1) | ("Exists", 2) | ("True" | "False", 0) => return self.logic(e, ctx),
                    ("False.elim" | "False.rec" | "absurd", _) if !self.k.is_proof(e) => {
                        return r"\text{(no value: this case cannot occur)}".into();
                    }
                    ("Nat.zero", 0) => return "0".into(),
                    ("Bool.true", 0) => return r"\mathrm{true}".into(),
                    ("Bool.false", 0) => return r"\mathrm{false}".into(),
                    ("Quot.mk", 3) => {
                        let (r, a) = (self.math(args[1], 0), self.math(args[2], 0));
                        return format!(r"[{a}]_{{{r}}}");
                    }
                    ("Quotient.mk", 3) => {
                        let (r, a) = (self.math(args[1], 0), self.math(args[2], 0));
                        return format!(r"[{a}]_{{{r}}}");
                    }
                    ("Quot.lift" | "Quotient.lift", 5) => {
                        return format!(r"\widetilde{{({})}}", self.math(args[3], 0));
                    }
                    ("Quot.lift", n) if n >= 6 => {
                        let (g, q) = (self.math(args[3], 0), self.math(args[5], 0));
                        return format!(r"\widetilde{{({g})}}({q})");
                    }
                    ("Quotient.lift", n) if n >= 6 => {
                        let (g, q) = (self.math(args[3], 0), self.math(args[5], 0));
                        return format!(r"\widetilde{{({g})}}({q})");
                    }
                    // Hilbert's choice: the value depends on the predicate, not on the proof.
                    ("Classical.choose", 3) => {
                        let (v, body) = self.bound(args[1]);
                        let dom = self.math(args[0], 51);
                        return paren(format!(r"\varepsilon\, {v} \in {dom}.\, {body}"), 1, ctx);
                    }
                    ("Classical.choice", 2) => {
                        return format!(r"\mathrm{{choice}}_{{{}}}", self.math(args[0], 0));
                    }
                    ("OfScientific.ofScientific", 5) => {
                        if let Some(s) = self.decimal(args[2], args[3], args[4]) {
                            return s;
                        }
                    }
                    ("GetElem.getElem", n) if n >= 8 => {
                        let (c, i) = (self.math(args[5], 100), self.math(args[6], 0));
                        let mut s = format!("{c}[{i}]");
                        if n > 8 {
                            let mut rest = vec![];
                            for &a in &args[8..] {
                                if !self.k.is_proof(a) {
                                    rest.push(self.math(a, 0));
                                }
                            }
                            if !rest.is_empty() {
                                s = format!("{s}({})", rest.join(r",\allowbreak "));
                            }
                        }
                        return s;
                    }
                    ("List.nil", _) if explicit.is_empty() => return r"[\,]".into(),
                    ("List.cons", 3) => {
                        if let Some(items) = self.list_literal(e) {
                            let v: Vec<String> = items.into_iter().map(|x| self.math(x, 0)).collect();
                            return format!("[{}]", v.join(r",\allowbreak "));
                        }
                    }
                    ("OfNat.ofNat", 3) => {
                        if let Term::Nat(v) = *self.k.env.t(args[1]) {
                            let v = self.k.env.lit(v).to_string();
                            let v = break_digits(&v);
                            return match self.odd_instance(args[2]) {
                                Some(t) => format!(r"{{{v}}}_{{[\mathrm{{{t}}}]}}"),
                                None => v,
                            };
                        }
                    }
                    _ => {}
                }
                // A user-written instance means the usual symbol would mislead.
                let odd = inst.iter().find_map(|&i| self.odd_instance(i));
                if let Some((s, used)) = self.notation(&name, &explicit, &args, if odd.is_some() { 0 } else { ctx }) {
                    let mut s = match odd {
                        Some(t) => format!(r"({s})_{{[\text{{using }}\mathrm{{{t}}}]}}"),
                        None => s,
                    };
                    if explicit.len() > used && used > 0 {
                        let rest: Vec<String> = explicit[used..].iter().map(|&a| self.math(a, 0)).collect();
                        s = format!("({s})({})", rest.join(r",\allowbreak "));
                    }
                    return s;
                }
            }
            let mut s = self.symbol(n);
            if let Some(t) = inst.iter().find_map(|&i| self.odd_instance(i)) {
                s = format!(r"{{{s}}}_{{[\text{{using }}\mathrm{{{t}}}]}}");
            }
            fs = Some(s);
        }
        let fs = match fs {
            Some(s) => s,
            None => self.math(f, 100),
        };
        // By proof irrelevance the value does not depend on which proof is passed.
        let written = explicit.len();
        let explicit: Vec<E> = explicit.into_iter().filter(|&a| !self.k.is_proof(a)).collect();
        if explicit.is_empty() {
            // Only proofs were passed explicitly: the hidden arguments matter, so name the value's set.
            if written > 0 && written < args.len() && !self.k.is_proof(e) && !is_decision(self.k.env.head_const(e).map(|c| self.k.env.n(c))) {
                if let Ok(t) = self.k.infer(e) {
                    let t = self.math(t, 0);
                    return format!(r"{{{fs}}}_{{{t}}}");
                }
            }
            return fs;
        }
        let a: Vec<String> = explicit.iter().map(|&a| self.math(a, 0)).collect();
        format!("{fs}({})", a.join(r",\allowbreak "))
    }

    /// `OfScientific.ofScientific m neg e` written as the decimal it was typed as.
    fn decimal(&mut self, m: E, neg: E, e: E) -> Option<String> {
        let number = |t: &mut Tr, x: E| -> Option<String> {
            let mut x = x;
            let (_, args) = t.k.env.spine(x);
            if args.len() == 3 {
                x = args[1];
            }
            match *t.k.env.t(x) {
                Term::Nat(s) => Some(t.k.env.lit(s).to_string()),
                _ => None,
            }
        };
        let (m, e) = (number(self, m)?, number(self, e)?.parse::<usize>().ok()?);
        let negative = self.k.env.head_const(neg).map(|c| self.k.env.n(c) == "Bool.true")?;
        Some(match (negative, e) {
            (_, 0) => m,
            (true, e) if e < 40 => {
                let m = format!("{m:0>width$}", width = e + 1);
                format!("{}.{}", &m[..m.len() - e], &m[m.len() - e..])
            }
            (true, e) => format!(r"{m} \cdot 10^{{-{e}}}"),
            (false, e) => format!(r"{m} \cdot 10^{{{e}}}"),
        })
    }

    /// The elements of a short list written out with `::` down to `[]`.
    fn list_literal(&self, mut e: E) -> Option<Vec<E>> {
        let mut out = vec![];
        while out.len() <= 200 {
            let (f, args) = self.k.env.spine(e);
            let c = self.k.env.head_const(f)?;
            match (self.k.env.n(c), args.len()) {
                ("List.cons", 3) if !self.user.contains(&c) => {
                    out.push(args[1]);
                    e = args[2];
                }
                ("List.nil", 1) => return Some(out),
                _ => return None,
            }
        }
        None
    }

    /// A `match` (or `casesOn`) occurring inside a formula, written with braces.
    fn cases_of(&mut self, f: E, args: &[E], depth: u32) -> Option<String> {
        let Term::Const(n, us) = *self.k.env.t(f) else { return None };
        if self.user.contains(&n) || depth > 6 {
            return None;
        }
        let name = self.k.env.n(n).to_string();
        if name.contains(".match_") {
            let v = self.k.unfold(n, us)?;
            let body = self.k.beta(v, args);
            let body = self.hb(body);
            let (f, args) = self.k.env.spine(body);
            return match self.cases_of(f, &args, depth + 1) {
                Some(s) => Some(s),
                None => Some(self.math(body, 0)),
            };
        }
        if !name.ends_with(".casesOn") {
            return None;
        }
        let (_, ctors, major, first, end, _) = self.elim_shape(&name)?;
        if args.len() < end {
            return None;
        }
        let on = self.math(args[major], 51);
        if ctors.is_empty() {
            return Some(format!(r"\text{{(no value: }} {on} \text{{ cannot exist)}}"));
        }
        let mut rows = vec![];
        for (ci, &ctor) in ctors.iter().enumerate() {
            let mark = self.mark();
            let mut minor = args[first + ci];
            let mut want = self.minor_type(f, args, first + ci);
            let mut vars = vec![];
            for _ in 0..self.field_count(ctor) {
                let (x, _, rest, w) = self.intro(minor, want)?;
                minor = rest;
                want = w;
                if let Some(i) = self.fvar_id(x) {
                    vars.push(self.var(i));
                }
            }
            let (minor, _) = self.specialise(&args[end..], minor, want, false);
            let pat = self.pattern(ctor, &vars);
            let body = self.math(minor, 0);
            if ctors.len() == 1 {
                // A single constructor: this only takes the value apart.
                self.release(mark);
                return Some(format!(r"\left({body} \text{{ where }} {pat} = {on}\right)"));
            }
            rows.push((body, format!(r"\text{{if }} {on} = {pat}")));
            self.release(mark);
        }
        Some(braces(&rows))
    }

    /// Arguments of a recursive call: a tuple is spread into several arguments.
    pub fn tuple(&mut self, e: E) -> String {
        let (f, args) = self.k.env.spine(e);
        if self.k.env.head_const(f).is_some_and(|n| self.k.env.n(n) == "PSigma.mk") && args.len() == 4 {
            let a = self.math(args[2], 0);
            return format!(r"{a},\allowbreak {}", self.tuple(args[3]));
        }
        self.math(e, 0)
    }

    fn type_name(&mut self, name: &str, args: &[E], ctx: u8) -> Option<String> {
        Some(match (name, args.len()) {
            ("Nat", 0) => r"\mathbb{N}".into(),
            ("Int", 0) => r"\mathbb{Z}".into(),
            ("Rat", 0) => r"\mathbb{Q}".into(),
            ("Real", 0) => r"\mathbb{R}".into(),
            ("Complex", 0) => r"\mathbb{C}".into(),
            ("Bool", 0) => r"\mathbb{B}".into(),
            ("Subtype", 2) => {
                let (v, body) = self.bound(args[1]);
                format!(r"\{{ {v} \in {} \mid {body} \}}", self.math(args[0], 0))
            }
            ("Quot", 2) => paren(format!(r"{} / {}", self.math(args[0], 71), self.math(args[1], 71)), 70, ctx),
            ("Quotient", 2) => paren(format!(r"{} / {}", self.math(args[0], 71), self.math(args[1], 71)), 70, ctx),
            ("Unit" | "PUnit", 0) => r"\{\ast\}".into(),
            ("Empty", 0) => r"\varnothing".into(),
            ("List", 1) => format!(r"\operatorname{{List}}({})", self.math(args[0], 0)),
            ("Set", 1) => format!(r"\mathcal{{P}}({})", self.math(args[0], 0)),
            ("Finset", 1) => format!(r"\mathcal{{P}}_{{\mathrm{{fin}}}}({})", self.math(args[0], 0)),
            ("Fin", 1) => format!(r"\{{0, \dots, {} - 1\}}", self.math(args[0], 65)),
            ("Prod", 2) => {
                let (a, b) = (self.math(args[0], 71), self.math(args[1], 70));
                paren(format!(r"{a} \times {b}"), 70, ctx)
            }
            ("Sigma" | "PSigma", 2) => {
                let a = self.math(args[0], 71);
                if let Term::Lam(n, ty, body, _) = *self.k.env.t(args[1]) {
                    let dependent = self.k.env.uses(body, 0, &mut HashSet::new());
                    let (_, v, b) = self.open(n, ty, body, None);
                    let b = self.math(b, 70);
                    let s = if dependent { format!(r"\sum_{{{} \in {a}}} {b}", ident(&v)) } else { format!(r"{a} \times {b}") };
                    paren(s, if dependent { 30 } else { 70 }, ctx)
                } else {
                    return None;
                }
            }
            ("Sum", 2) => {
                let (a, b) = (self.math(args[0], 66), self.math(args[1], 65));
                paren(format!(r"{a} \sqcup {b}"), 65, ctx)
            }
            _ => return None,
        })
    }

    /// A proposition in logical notation.
    pub fn logic(&mut self, e: E, ctx: u8) -> String {
        self.named_if_long(e, |t, e| t.logic_inner(e, ctx))
    }
    fn logic_inner(&mut self, e: E, ctx: u8) -> String {
        if let Term::Pi(n, ty, body, bi) = *self.k.env.t(e) {
            let dependent = self.k.env.uses(body, 0, &mut HashSet::new());
            if self.k.is_prop(ty) && !dependent {
                let a = self.logic(ty, 26);
                let (_, _, b) = self.open(n, ty, body, None);
                let b = self.logic(b, 25);
                return paren(format!(r"{a} \Longrightarrow {b}"), 25, ctx);
            }
            let (_, first, mut rest) = self.open(n, ty, body, None);
            let mut names = vec![ident(&first)];
            while let Term::Pi(n2, ty2, body2, bi2) = *self.k.env.t(rest) {
                if ty2 != ty || bi2 != bi || self.k.is_prop(ty) {
                    break;
                }
                let (_, nm, r) = self.open(n2, ty2, body2, None);
                names.push(ident(&nm));
                rest = r;
            }
            let all = names.join(",");
            let intro = if self.k.is_prop(ty) {
                format!(r"\forall {all} \text{{ proving }} {}", self.logic(ty, 51))
            } else if let Term::Sort(l) = *self.k.env.t(ty) {
                format!(r"\forall {all} : {}", self.sort(l))
            } else if bi == Bi::Inst {
                format!(r"\forall {all} : {}", self.math(ty, 0))
            } else {
                format!(r"\forall {all} \in {}", self.math(ty, 51))
            };
            let b = self.logic(rest, 0);
            return paren(format!(r"{intro},\; {b}"), 0, ctx);
        }
        let (f, args) = self.k.env.spine(e);
        if let Some(n) = self.k.env.head_const(f) {
            if !self.user.contains(&n) {
                // Different connectives are always bracketed against each other.
                let child = |t: &mut Tr, a: E, own: &str, p: u8| {
                    let other = t.k.env.head_const(a).map(|c| t.k.env.n(c).to_string());
                    let mixed = matches!(other.as_deref(), Some("And" | "Or")) && other.as_deref() != Some(own);
                    t.logic(a, if mixed { 90 } else { p })
                };
                match (self.k.env.n(n), args.len()) {
                    ("And", 2) => {
                        let (a, b) = (child(self, args[0], "And", 41), child(self, args[1], "And", 40));
                        return paren(format!(r"{a} \land {b}"), 40, ctx);
                    }
                    ("Or", 2) => {
                        let (a, b) = (child(self, args[0], "Or", 36), child(self, args[1], "Or", 35));
                        return paren(format!(r"{a} \lor {b}"), 35, ctx);
                    }
                    ("Iff", 2) => {
                        let (a, b) = (self.logic(args[0], 26), self.logic(args[1], 26));
                        return paren(format!(r"{a} \iff {b}"), 20, ctx);
                    }
                    ("Not", 1) => {
                        let a = self.logic(args[0], 90);
                        return format!(r"\neg {a}");
                    }
                    ("True", 0) => return r"\top".into(),
                    ("False", 0) => return r"\bot".into(),
                    ("Exists", 2) => {
                        let dom = self.math(args[0], 51);
                        let (v, body) = if let Term::Lam(x, ty, body, _) = *self.k.env.t(args[1]) {
                            let (_, name, b) = self.open(x, ty, body, None);
                            (ident(&name), self.logic(b, 0))
                        } else {
                            ("x".to_string(), format!("{}(x)", self.math(args[1], 100)))
                        };
                        return paren(format!(r"\exists {v} \in {dom},\; {body}"), 0, ctx);
                    }
                    _ => {}
                }
            }
        }
        self.math(e, ctx)
    }

    /// A statement as it appears in running text (math mode delimiters included).
    pub fn statement(&mut self, e: E) -> String {
        let e = self.hb(e);
        let (f, args) = self.k.env.spine(e);
        if let Some(n) = self.k.env.head_const(f) {
            if !self.user.contains(&n) {
                match (self.k.env.n(n), args.len()) {
                    ("False", 0) => return "a contradiction".into(),
                    ("Iff", 2) => {
                        let (a, b) = (self.logic(args[0], 21), self.logic(args[1], 21));
                        return format!("${a}$ if and only if ${b}$");
                    }
                    ("Exists", 2) => {
                        if let Term::Lam(x, ty, body, _) = *self.k.env.t(args[1]) {
                            let mark = self.mark();
                            let dom = self.math(args[0], 51);
                            let (_, name, b) = self.open(x, ty, body, None);
                            let b = self.statement(b);
                            self.release(mark);
                            return format!(r"there exists ${} \in {dom}$ such that {b}", ident(&name));
                        }
                    }
                    _ => {}
                }
            }
        }
        format!("${}$", self.logic(e, 0))
    }
}

/// English names of results every mathematician knows.
pub fn famous(name: &str) -> Option<&'static str> {
    Some(match name {
        "Nat.add_comm" | "add_comm" | "Int.add_comm" => "commutativity of addition",
        "Nat.mul_comm" | "mul_comm" | "Int.mul_comm" => "commutativity of multiplication",
        "Nat.add_assoc" | "add_assoc" | "Int.add_assoc" => "associativity of addition",
        "Nat.mul_assoc" | "mul_assoc" | "Int.mul_assoc" => "associativity of multiplication",
        "Nat.left_distrib" | "Nat.right_distrib" | "Nat.mul_add" | "Nat.add_mul" | "left_distrib" | "right_distrib" | "mul_add" | "add_mul" => "distributivity",
        "Nat.le_trans" | "le_trans" | "Int.le_trans" => r"transitivity of $\le$",
        "Nat.lt_trans" | "lt_trans" | "Int.lt_trans" => "transitivity of $<$",
        "le_antisymm" | "Nat.le_antisymm" => r"antisymmetry of $\le$",
        "Classical.em" => "the law of excluded middle",
        _ => return None,
    })
}

#[cfg(test)]
mod string_tests {
    #[test]
    fn an_escaped_character_differs_from_the_same_text_typed_out() {
        assert_ne!(super::quoted("\u{6F22}"), super::quoted("\\u{6F22}"));
        assert!(!super::quoted("\u{6F22}").contains("[U+"));
    }
}
