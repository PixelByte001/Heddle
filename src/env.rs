//! The kernel environment: hash-consed terms plus the declarations read from an export file.

use crate::json::{parse, Json};
use std::collections::HashMap;
use std::io::BufRead;

pub type E = u32;
pub type N = u32;
pub type L = u32;
/// Index of an interned list of universe levels.
pub type U = u32;

/// A growable array stored in fixed blocks, so that growing never needs a second copy of
/// gigabytes of data.
pub struct Chunked<T> {
    blocks: Vec<Vec<T>>,
    len: usize,
}
const BLOCK: usize = 1 << 20;
impl<T: Copy> Chunked<T> {
    pub fn new() -> Self {
        Chunked { blocks: vec![], len: 0 }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn push(&mut self, x: T) {
        if self.len / BLOCK == self.blocks.len() {
            self.blocks.push(Vec::with_capacity(BLOCK));
        }
        self.blocks[self.len / BLOCK].push(x);
        self.len += 1;
    }
    pub fn at(&self, i: usize) -> &T {
        &self.blocks[i / BLOCK][i % BLOCK]
    }
    pub fn set(&mut self, i: usize, x: T) {
        self.blocks[i / BLOCK][i % BLOCK] = x;
    }
    pub fn truncate(&mut self, n: usize) {
        if n < self.len {
            self.blocks.truncate(n.div_ceil(BLOCK));
            if let Some(last) = self.blocks.last_mut() {
                last.truncate(n - (n - 1) / BLOCK * BLOCK);
            }
            self.len = n;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Bi {
    Default,
    Implicit,
    Strict,
    Inst,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Term {
    BVar(u32),
    FVar(u32),
    Sort(L),
    Const(N, U),
    App(E, E),
    Lam(N, E, E, Bi),
    Pi(N, E, E, Bi),
    Let(N, E, E, E),
    Proj(N, u32, E),
    Nat(u32),
    Str(u32),
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Level {
    Zero,
    Succ(L),
    Max(L, L),
    IMax(L, L),
    Param(N),
}

#[derive(Clone)]
pub enum Kind {
    Axiom,
    Def(E),
    Thm(E),
    Opaque(E),
    Quot,
    Induct { params: u32, indices: u32, ctors: Vec<N> },
    Ctor { params: u32 },
    Rec { params: u32, indices: u32, motives: u32, minors: u32, rules: Vec<(N, u32, E)> },
}

#[derive(Clone)]
pub struct Decl {
    pub name: N,
    pub level_params: Vec<N>,
    pub ty: E,
    pub kind: Kind,
}

impl Decl {
    pub fn value(&self) -> Option<E> {
        match self.kind {
            Kind::Def(v) | Kind::Thm(v) | Kind::Opaque(v) => Some(v),
            _ => None,
        }
    }
}

/// Keeps `«»` only where the dotted spelling would otherwise be ambiguous (as when loading).
fn normalise_name(s: &str) -> String {
    let (mut parts, mut part, mut quoted) = (vec![], String::new(), false);
    for c in s.chars() {
        match c {
            '«' if !quoted => quoted = true,
            '»' if quoted => quoted = false,
            '.' if !quoted => parts.push(std::mem::take(&mut part)),
            c => part.push(c),
        }
    }
    parts.push(part);
    let quote = |p: &String| if p.contains('.') && !p.starts_with("_@") || p.contains(' ') { format!("«{p}»") } else { p.clone() };
    parts.iter().map(quote).collect::<Vec<_>>().join(".")
}

pub struct Env {
    terms: Chunked<Term>,
    /// 1 + the largest loose bound-variable index in each term (0 = closed).
    range: Chunked<u16>,
    /// Terms below `base` come from the export (already shared by the exporter).
    /// Terms above it are temporaries, shared through `scratch` and dropped per declaration.
    base: usize,
    scratch: HashMap<Term, E>,
    pub levels: Vec<Level>,
    level_ids: HashMap<Level, L>,
    level_lists: Vec<Box<[L]>>,
    level_list_ids: HashMap<Box<[L]>, U>,
    literals: Vec<Box<str>>,
    literal_ids: HashMap<Box<str>, u32>,
    pub names: Vec<Box<str>>,
    name_ids: HashMap<Box<str>, N>,
    pub decls: HashMap<N, Decl>,
    pub order: Vec<N>,
    pub lean_version: String,
    /// Which axioms each term and declaration depends on (ids into `ax_sets`), filled while loading.
    ax_term: Chunked<u32>,
    ax_decl: HashMap<N, u32>,
    pub ax_sets: Vec<Vec<N>>,
    ax_ids: HashMap<Vec<N>, u32>,
}

impl Env {
    fn new() -> Env {
        let mut env = Env {
            terms: Chunked::new(),
            range: Chunked::new(),
            base: usize::MAX,
            scratch: HashMap::new(),
            levels: vec![],
            level_ids: HashMap::new(),
            level_lists: vec![],
            level_list_ids: HashMap::new(),
            literals: vec![],
            literal_ids: HashMap::new(),
            names: vec![],
            name_ids: HashMap::new(),
            decls: HashMap::new(),
            order: vec![],
            lean_version: String::new(),
            ax_term: Chunked::new(),
            ax_decl: HashMap::new(),
            ax_sets: vec![vec![]],
            ax_ids: HashMap::from([(vec![], 0)]),
        };
        env.name("");
        env.level(Level::Zero);
        env
    }

    pub fn name(&mut self, s: &str) -> N {
        if let Some(&n) = self.name_ids.get(s) {
            return n;
        }
        let id = self.names.len() as N;
        self.names.push(s.into());
        self.name_ids.insert(s.into(), id);
        id
    }
    /// Finds a name as written by Lean, whichever of its components were quoted with `«»`.
    pub fn lookup_name(&self, s: &str) -> Option<N> {
        self.name_ids.get(s).or_else(|| self.name_ids.get(&*normalise_name(s))).copied()
    }
    pub fn n(&self, n: N) -> &str {
        &self.names[n as usize]
    }
    pub fn literal(&mut self, s: &str) -> u32 {
        if let Some(&i) = self.literal_ids.get(s) {
            return i;
        }
        let id = self.literals.len() as u32;
        self.literals.push(s.into());
        self.literal_ids.insert(s.into(), id);
        id
    }
    pub fn lit(&self, i: u32) -> &str {
        &self.literals[i as usize]
    }
    pub fn level_list(&mut self, l: Vec<L>) -> U {
        let l: Box<[L]> = l.into();
        if let Some(&i) = self.level_list_ids.get(&l) {
            return i;
        }
        let id = self.level_lists.len() as U;
        self.level_lists.push(l.clone());
        self.level_list_ids.insert(l, id);
        id
    }
    pub fn us(&self, u: U) -> &[L] {
        &self.level_lists[u as usize]
    }

    pub fn level(&mut self, l: Level) -> L {
        if let Some(&i) = self.level_ids.get(&l) {
            return i;
        }
        let id = self.levels.len() as L;
        self.levels.push(l.clone());
        self.level_ids.insert(l, id);
        id
    }

    fn push(&mut self, t: Term) -> E {
        let r = |e: E| *self.range.at(e as usize) as u32;
        let range = match t {
            Term::BVar(i) => i + 1,
            Term::App(f, a) => r(f).max(r(a)),
            Term::Lam(_, ty, b, _) | Term::Pi(_, ty, b, _) => r(ty).max(r(b).saturating_sub(1)),
            Term::Let(_, ty, v, b) => r(ty).max(r(v)).max(r(b).saturating_sub(1)),
            Term::Proj(_, _, s) => r(s),
            _ => 0,
        };
        let id = self.terms.len() as E;
        self.terms.push(t);
        self.range.push(range.min(u16::MAX as u32) as u16);
        id
    }
    /// A temporary term created during translation.
    pub fn mk(&mut self, t: Term) -> E {
        if let Some(&i) = self.scratch.get(&t) {
            return i;
        }
        let id = self.push(t);
        self.scratch.insert(t, id);
        id
    }
    /// Forget all temporary terms.
    pub fn clear_scratch(&mut self) {
        self.terms.truncate(self.base);
        self.range.truncate(self.base);
        self.scratch = HashMap::new();
    }
    pub fn t(&self, e: E) -> &Term {
        self.terms.at(e as usize)
    }
    pub fn loose(&self, e: E) -> u32 {
        *self.range.at(e as usize) as u32
    }
    /// Structural equality, ignoring binder names (temporaries need not share ids with loaded terms).
    pub fn same(&self, a: E, b: E) -> bool {
        a == b
            || match (*self.t(a), *self.t(b)) {
                (Term::App(f, x), Term::App(g, y)) => self.same(f, g) && self.same(x, y),
                (Term::Lam(_, t, x, _), Term::Lam(_, u, y, _)) | (Term::Pi(_, t, x, _), Term::Pi(_, u, y, _)) => self.same(t, u) && self.same(x, y),
                (Term::Let(_, t, v, x), Term::Let(_, u, w, y)) => self.same(t, u) && self.same(v, w) && self.same(x, y),
                (Term::Proj(s, i, x), Term::Proj(r, j, y)) => s == r && i == j && self.same(x, y),
                (x, y) => x == y,
            }
    }

    /// The axiom set of a term, computed once per term (children first, no recursion).
    fn axioms_of(&mut self, root: E) -> u32 {
        while self.ax_term.len() < self.terms.len() {
            self.ax_term.push(u32::MAX);
        }
        let mut stack = vec![root];
        while let Some(&e) = stack.last() {
            if *self.ax_term.at(e as usize) != u32::MAX {
                stack.pop();
                continue;
            }
            let kids = match *self.t(e) {
                Term::App(f, a) => [Some(f), Some(a), None],
                Term::Lam(_, t, b, _) | Term::Pi(_, t, b, _) => [Some(t), Some(b), None],
                Term::Let(_, t, v, b) => [Some(t), Some(v), Some(b)],
                Term::Proj(_, _, x) => [Some(x), None, None],
                _ => [None, None, None],
            };
            let before = stack.len();
            stack.extend(kids.iter().flatten().filter(|&&k| *self.ax_term.at(k as usize) == u32::MAX));
            if stack.len() > before {
                continue;
            }
            let set = match *self.t(e) {
                Term::Const(c, _) => self.ax_decl.get(&c).copied().unwrap_or(0),
                _ => kids.iter().flatten().fold(0, |acc, &k| {
                    let s = *self.ax_term.at(k as usize);
                    self.union(acc, s)
                }),
            };
            self.ax_term.set(e as usize, set);
            stack.pop();
        }
        *self.ax_term.at(root as usize)
    }
    fn union(&mut self, a: u32, b: u32) -> u32 {
        if a == b || b == 0 {
            return a;
        }
        if a == 0 {
            return b;
        }
        let mut v = self.ax_sets[a as usize].clone();
        v.extend_from_slice(&self.ax_sets[b as usize]);
        v.sort_unstable();
        v.dedup();
        self.intern_set(v)
    }
    fn intern_set(&mut self, v: Vec<N>) -> u32 {
        if let Some(&i) = self.ax_ids.get(&v) {
            return i;
        }
        let id = self.ax_sets.len() as u32;
        self.ax_sets.push(v.clone());
        self.ax_ids.insert(v, id);
        id
    }
    /// Every axiom the declaration depends on, directly or indirectly.
    pub fn axioms(&self, n: N) -> Vec<&str> {
        let set = self.ax_decl.get(&n).copied().unwrap_or(0);
        let mut v: Vec<&str> = self.ax_sets[set as usize].iter().map(|&a| self.n(a)).collect();
        v.sort_unstable();
        v
    }
    fn register(&mut self, d: Decl) {
        let name = d.name;
        let mut set = self.axioms_of(d.ty);
        if let Some(v) = d.value() {
            let s = self.axioms_of(v);
            set = self.union(set, s);
        }
        if matches!(d.kind, Kind::Axiom) {
            let own = self.intern_set(vec![name]);
            set = self.union(set, own);
        }
        self.ax_decl.insert(name, set);
        if self.decls.insert(name, d).is_none() {
            self.order.push(name);
        }
    }

    pub fn app(&mut self, f: E, args: &[E]) -> E {
        args.iter().fold(f, |f, &a| self.mk(Term::App(f, a)))
    }
    /// Splits `f a b c` into `f` and `[a, b, c]`.
    pub fn spine(&self, mut e: E) -> (E, Vec<E>) {
        let mut args = vec![];
        while let Term::App(f, a) = *self.t(e) {
            args.push(a);
            e = f;
        }
        args.reverse();
        (e, args)
    }
    pub fn head_const(&self, e: E) -> Option<N> {
        match self.t(self.spine(e).0) {
            Term::Const(n, _) => Some(*n),
            _ => None,
        }
    }

    /// Does bound variable `k` occur in `e`?
    pub fn uses(&self, e: E, k: u32, seen: &mut std::collections::HashSet<(E, u32)>) -> bool {
        if self.loose(e) <= k || !seen.insert((e, k)) {
            return false;
        }
        match self.t(e) {
            Term::BVar(i) => *i == k,
            Term::App(f, a) => self.uses(*f, k, seen) || self.uses(*a, k, seen),
            Term::Lam(_, t, b, _) | Term::Pi(_, t, b, _) => self.uses(*t, k, seen) || self.uses(*b, k + 1, seen),
            Term::Let(_, t, v, b) => self.uses(*t, k, seen) || self.uses(*v, k, seen) || self.uses(*b, k + 1, seen),
            Term::Proj(_, _, s) => self.uses(*s, k, seen),
            _ => false,
        }
    }

    /// Replace bound variable 0 of `body` by the closed term `v`.
    pub fn inst(&mut self, body: E, v: E) -> E {
        debug_assert!(self.loose(v) == 0);
        self.inst_at(body, v, 0, &mut HashMap::new())
    }
    fn inst_at(&mut self, e: E, v: E, k: u32, memo: &mut HashMap<(E, u32), E>) -> E {
        if self.loose(e) <= k {
            return e;
        }
        if let Some(&r) = memo.get(&(e, k)) {
            return r;
        }
        let r = match self.t(e).clone() {
            Term::BVar(i) => {
                if i == k {
                    v
                } else if i > k {
                    self.mk(Term::BVar(i - 1))
                } else {
                    e
                }
            }
            Term::App(f, a) => {
                let (f, a) = (self.inst_at(f, v, k, memo), self.inst_at(a, v, k, memo));
                self.mk(Term::App(f, a))
            }
            Term::Lam(n, t, b, bi) => {
                let (t, b) = (self.inst_at(t, v, k, memo), self.inst_at(b, v, k + 1, memo));
                self.mk(Term::Lam(n, t, b, bi))
            }
            Term::Pi(n, t, b, bi) => {
                let (t, b) = (self.inst_at(t, v, k, memo), self.inst_at(b, v, k + 1, memo));
                self.mk(Term::Pi(n, t, b, bi))
            }
            Term::Let(n, t, x, b) => {
                let (t, x, b) = (self.inst_at(t, v, k, memo), self.inst_at(x, v, k, memo), self.inst_at(b, v, k + 1, memo));
                self.mk(Term::Let(n, t, x, b))
            }
            Term::Proj(s, i, x) => {
                let x = self.inst_at(x, v, k, memo);
                self.mk(Term::Proj(s, i, x))
            }
            _ => e,
        };
        memo.insert((e, k), r);
        r
    }

    fn level_subst(&mut self, l: L, ps: &[N], ls: &[L]) -> L {
        let new = match self.levels[l as usize].clone() {
            Level::Zero => return l,
            Level::Param(p) => return ps.iter().position(|&q| q == p).and_then(|i| ls.get(i).copied()).unwrap_or(l),
            Level::Succ(a) => Level::Succ(self.level_subst(a, ps, ls)),
            Level::Max(a, b) => Level::Max(self.level_subst(a, ps, ls), self.level_subst(b, ps, ls)),
            Level::IMax(a, b) => Level::IMax(self.level_subst(a, ps, ls), self.level_subst(b, ps, ls)),
        };
        self.level(new)
    }
    /// Instantiate universe parameters.
    pub fn subst_levels(&mut self, e: E, ps: &[N], ls: &[L]) -> E {
        if ps.is_empty() {
            return e;
        }
        self.sl(e, ps, ls, &mut HashMap::new())
    }
    fn sl(&mut self, e: E, ps: &[N], ls: &[L], memo: &mut HashMap<E, E>) -> E {
        if let Some(&r) = memo.get(&e) {
            return r;
        }
        let new = match self.t(e).clone() {
            Term::Sort(l) => Term::Sort(self.level_subst(l, ps, ls)),
            Term::Const(n, us) => {
                let us: Vec<L> = self.us(us).to_vec().into_iter().map(|u| self.level_subst(u, ps, ls)).collect();
                Term::Const(n, self.level_list(us))
            }
            Term::App(f, a) => Term::App(self.sl(f, ps, ls, memo), self.sl(a, ps, ls, memo)),
            Term::Lam(n, t, b, bi) => Term::Lam(n, self.sl(t, ps, ls, memo), self.sl(b, ps, ls, memo), bi),
            Term::Pi(n, t, b, bi) => Term::Pi(n, self.sl(t, ps, ls, memo), self.sl(b, ps, ls, memo), bi),
            Term::Let(n, t, v, b) => Term::Let(n, self.sl(t, ps, ls, memo), self.sl(v, ps, ls, memo), self.sl(b, ps, ls, memo)),
            Term::Proj(s, i, x) => Term::Proj(s, i, self.sl(x, ps, ls, memo)),
            t => t,
        };
        let r = self.mk(new);
        memo.insert(e, r);
        r
    }

    pub fn load(mut r: impl BufRead) -> Result<Env, String> {
        let mut env = Env::new();
        // export index -> our index
        let (mut names, mut levels, mut terms) = (vec![Some(0u32)], vec![Some(0u32)], Chunked::<u32>::new());
        let (mut line, mut lineno) = (String::new(), 0u64);
        loop {
            line.clear();
            if r.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
                break;
            }
            lineno += 1;
            let line = line.trim_end();
            if line.is_empty() {
                continue;
            }
            env.record(line, &mut names, &mut levels, &mut terms).map_err(|e| format!("line {lineno}: {e}"))?;
        }
        env.base = env.terms.len();
        if env.lean_version.is_empty() {
            return Err("no `meta` header: this is not a Lean export file (format 3.x)".into());
        }
        Ok(env)
    }

    fn record(&mut self, line: &str, names: &mut Vec<Option<u32>>, levels: &mut Vec<Option<u32>>, terms: &mut Chunked<u32>) -> Result<(), String> {
        fn put(v: &mut Vec<Option<u32>>, i: u32, x: u32) -> Result<(), String> {
            let i = i as usize;
            if i > v.len() + 1_000_000 {
                return Err("index out of sequence".into());
            }
            if i >= v.len() {
                v.resize(i + 1, None);
            }
            v[i] = Some(x);
            Ok(())
        }
        fn get(v: &[Option<u32>], j: &Json) -> Result<u32, String> {
            v.get(j.num()? as usize).copied().flatten().ok_or_else(|| "reference to an undefined index".into())
        }
        fn term(v: &Chunked<u32>, j: &Json) -> Result<E, String> {
            let i = j.num()? as usize;
            if i < v.len() && *v.at(i) != u32::MAX { Ok(*v.at(i)) } else { Err("reference to an undefined term".into()) }
        }
        fn put_term(v: &mut Chunked<u32>, i: u32, x: E) -> Result<(), String> {
            let i = i as usize;
            if i > v.len() + 1_000_000 {
                return Err("index out of sequence".into());
            }
            while v.len() <= i {
                v.push(u32::MAX);
            }
            v.set(i, x);
            Ok(())
        }
        let j = parse(line)?;
        if let Some(m) = j.get("meta") {
            let version = m.field("format")?.field("version")?.str()?;
            if !version.starts_with("3.") {
                return Err(format!("unsupported export format {version} (need 3.x)"));
            }
            self.lean_version = m.field("lean")?.field("version")?.str()?.to_string();
        } else if let Some(i) = j.get("in") {
            let (pre, part) = if let Some(s) = j.get("str") {
                let part = s.field("str")?.str()?;
                // Quote components that would make the dotted spelling ambiguous.
                let part = if part.contains('.') && !part.starts_with("_@") || part.contains(' ') { format!("«{part}»") } else { part.to_string() };
                (get(names, s.field("pre")?)?, part)
            } else {
                let s = j.field("num")?;
                (get(names, s.field("pre")?)?, s.u("i")?.to_string())
            };
            let full = if pre == 0 { part } else { format!("{}.{part}", self.n(pre)) };
            let id = self.name(&full);
            put(names, i.num()?, id)?;
        } else if let Some(i) = j.get("il") {
            let l = if let Some(a) = j.get("succ") {
                Level::Succ(get(levels, a)?)
            } else if let Some(a) = j.get("param") {
                Level::Param(get(names, a)?)
            } else {
                let (a, imax) = match j.get("max") {
                    Some(a) => (a, false),
                    None => (j.field("imax")?, true),
                };
                let a = a.arr()?;
                if a.len() != 2 {
                    return Err("max needs two levels".into());
                }
                let (x, y) = (get(levels, &a[0])?, get(levels, &a[1])?);
                if imax { Level::IMax(x, y) } else { Level::Max(x, y) }
            };
            let id = self.level(l);
            put(levels, i.num()?, id)?;
        } else if let Some(i) = j.get("ie") {
            let t = if let Some(x) = j.get("bvar") {
                Term::BVar(x.num()?)
            } else if let Some(x) = j.get("sort") {
                Term::Sort(get(levels, x)?)
            } else if let Some(c) = j.get("const") {
                let us = c.field("us")?.arr()?.iter().map(|u| get(levels, u)).collect::<Result<_, _>>()?;
                Term::Const(get(names, c.field("name")?)?, self.level_list(us))
            } else if let Some(a) = j.get("app") {
                Term::App(term(terms, a.field("fn")?)?, term(terms, a.field("arg")?)?)
            } else if let Some((b, lam)) = j.get("lam").map(|b| (b, true)).or_else(|| j.get("forallE").map(|b| (b, false))) {
                let bi = match b.field("binderInfo")?.str()? {
                    "implicit" => Bi::Implicit,
                    "strictImplicit" => Bi::Strict,
                    "instImplicit" => Bi::Inst,
                    _ => Bi::Default,
                };
                let (n, t, body) = (get(names, b.field("name")?)?, term(terms, b.field("type")?)?, term(terms, b.field("body")?)?);
                if lam { Term::Lam(n, t, body, bi) } else { Term::Pi(n, t, body, bi) }
            } else if let Some(l) = j.get("letE") {
                Term::Let(get(names, l.field("name")?)?, term(terms, l.field("type")?)?, term(terms, l.field("value")?)?, term(terms, l.field("body")?)?)
            } else if let Some(p) = j.get("proj") {
                Term::Proj(get(names, p.field("typeName")?)?, p.u("idx")?, term(terms, p.field("struct")?)?)
            } else if let Some(n) = j.get("natVal") {
                Term::Nat(self.literal(n.str()?))
            } else if let Some(s) = j.get("strVal") {
                Term::Str(self.literal(s.str()?))
            } else if let Some(m) = j.get("mdata") {
                // Metadata has no logical content.
                let x = term(terms, m.field("expr")?)?;
                return put_term(terms, i.num()?, x);
            } else {
                return Err("unknown expression kind".into());
            };
            let id = self.push(t);
            put_term(terms, i.num()?, id)?;
        } else {
            let decl = |env: &mut Env, d: &Json, kind: Kind| -> Result<(), String> {
                let name = get(names, d.field("name")?)?;
                let level_params = d.field("levelParams")?.arr()?.iter().map(|u| get(names, u)).collect::<Result<_, _>>()?;
                let ty = term(terms, d.field("type")?)?;
                env.register(Decl { name, level_params, ty, kind });
                Ok(())
            };
            if let Some(d) = j.get("axiom") {
                decl(self, d, Kind::Axiom)?;
            } else if let Some(d) = j.get("def") {
                decl(self, d, Kind::Def(term(terms, d.field("value")?)?))?;
            } else if let Some(d) = j.get("thm") {
                decl(self, d, Kind::Thm(term(terms, d.field("value")?)?))?;
            } else if let Some(d) = j.get("opaque") {
                decl(self, d, Kind::Opaque(term(terms, d.field("value")?)?))?;
            } else if let Some(d) = j.get("quot") {
                decl(self, d, Kind::Quot)?;
            } else if let Some(g) = j.get("inductive") {
                for d in g.field("types")?.arr()? {
                    let ctors = d.field("ctors")?.arr()?.iter().map(|u| get(names, u)).collect::<Result<_, _>>()?;
                    decl(self, d, Kind::Induct { params: d.u("numParams")?, indices: d.u("numIndices")?, ctors })?;
                }
                for d in g.field("ctors")?.arr()? {
                    let k = Kind::Ctor { params: d.u("numParams")? };
                    decl(self, d, k)?;
                }
                for d in g.field("recs")?.arr()? {
                    let mut rules = vec![];
                    for r in d.field("rules")?.arr()? {
                        rules.push((get(names, r.field("ctor")?)?, r.u("nfields")?, term(terms, r.field("rhs")?)?));
                    }
                    let k = Kind::Rec { params: d.u("numParams")?, indices: d.u("numIndices")?, motives: d.u("numMotives")?, minors: d.u("numMinors")?, rules };
                    decl(self, d, k)?;
                }
            } else {
                return Err("unknown record".into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::normalise_name;

    #[test]
    fn quoted_name_components() {
        assert_eq!(normalise_name("«my fun»"), "«my fun»");
        assert_eq!(normalise_name("«Plain».x"), "Plain.x");
        assert_eq!(normalise_name("a.«b.c»"), "a.«b.c»");
    }
}
