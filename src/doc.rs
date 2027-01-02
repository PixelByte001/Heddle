//! The paper itself: theorems, definitions, the appendix of cited lemmas.

use crate::env::*;
use crate::latex::{ident, text_escape};
use crate::tex::{last_component, Tr};
use std::collections::{HashMap, HashSet};

pub const PREAMBLE: &str = r"\documentclass[11pt]{article}
\usepackage[T1]{fontenc}
\usepackage[margin=2.6cm]{geometry}
\usepackage{amsmath,amssymb,amsthm}
\usepackage[hidelinks]{hyperref}
\newtheorem{theorem}{Theorem}
\newtheorem{lemma}{Lemma}
\newtheorem{definition}[theorem]{Definition}
\newtheorem{axiom}[theorem]{Axiom}
\renewcommand{\thelemma}{A.\arabic{lemma}}
\newcommand{\dotminus}{\mathbin{\dot{\smash{-}}}}
\newcommand{\leanname}[1]{{\normalfont\footnotesize\ttfamily #1}}
\newcount\proofdepth
\newenvironment{indented}{\par\ifnum\proofdepth<8 \advance\leftskip 1.4em\fi\advance\proofdepth 1\relax}{\par}
\setlength{\parindent}{0pt}
\setlength{\parskip}{4pt plus 1pt}
\allowdisplaybreaks
\sloppy
\emergencystretch=3em
\hbadness=10000 \hfuzz=2pt
\begin{document}
";

pub const CONVENTIONS: &str = r"\section*{Conventions}
This document was generated mechanically from terms checked by the Lean kernel.
$\mathbb{N}$ contains $0$. On $\mathbb{N}$, $a \dotminus b$ is truncated subtraction (equal to $0$ when $b \ge a$)
and $\lfloor a/b \rfloor$ is the quotient of Euclidean division. On $\mathbb{Z}$, $\operatorname{div}$ and $\bmod$
are Euclidean quotient and remainder. Division and remainder by zero are defined: $a/0 = 0$ and $a \bmod 0 = a$.
A subscript such as $n_{\mathbb{Z}}$ denotes the image of $n$ under the canonical embedding.
A subscript $[\text{using } \ldots]$ on an operation marks a non-standard structure defined by the author.
Arguments that Lean infers automatically, and decidability assumptions, are not written.
Arguments that are proofs are not written (a value never depends on which proof is used), nor is transport
along an equality; elements of a subset such as $\{x \mid p(x)\}$ are identified with elements of the whole set.
$a \cong b$ means that $a$ and $b$ are equal although Lean assigns them different types.
An operation marked $\mathrm{mod}\,n$ wraps around, and one marked with a machine type (such as $\mathsf{Float}$)
is that type's operation, which need not obey the laws of arithmetic.
$[a]_r$ is the class of $a$ in the quotient by $r$, and $\widetilde{f}$ is the map that $f$ induces on a quotient.
$\mathbb{B}$ is the set of the two truth values that a computation can return.
In a quoted string, \textbackslash{}u\{\ldots\} stands for the character with that code.
A name $\mathsf{E}_k$ stands for a long expression, defined beside the place where it is used.
Logic is classical; the axioms used are propositional extensionality, the axiom of choice and quotient soundness,
and any other axiom is announced at the theorem that needs it.
";

fn class_phrase(name: &str) -> Option<&'static str> {
    Some(match name {
        "Semigroup" => "a semigroup",
        "Monoid" => "a monoid",
        "CommMonoid" => "a commutative monoid",
        "Group" => "a group",
        "CommGroup" => "an abelian group",
        "AddMonoid" => "an additive monoid",
        "AddCommMonoid" => "an additive commutative monoid",
        "AddGroup" => "an additive group",
        "AddCommGroup" => "an additive abelian group",
        "Semiring" => "a semiring",
        "CommSemiring" => "a commutative semiring",
        "Ring" => "a ring",
        "CommRing" => "a commutative ring",
        "IsDomain" => "an integral domain",
        "Field" => "a field",
        "Preorder" => "a preordered set",
        "PartialOrder" => "a partially ordered set",
        "LinearOrder" => "a totally ordered set",
        "Lattice" => "a lattice",
        "TopologicalSpace" => "a topological space",
        "MetricSpace" => "a metric space",
        "NormedAddCommGroup" => "a normed abelian group",
        "Fintype" | "Finite" => "a finite set",
        "Nonempty" | "Inhabited" => "nonempty",
        _ => return None,
    })
}

/// How a parameter is built out of constructors inside a defining equation.
type Patterns = HashMap<u32, (N, Vec<u32>)>;

struct Rows {
    params: Vec<u32>,
    patterns: Patterns,
    conditions: Vec<String>,
    rows: Vec<(String, String, String)>,
    name: String,
}

impl Tr {
    fn show_param(&mut self, id: u32, p: &Patterns, depth: u32) -> String {
        match p.get(&id) {
            Some((ctor, fields)) if depth < 20 => {
                let (ctor, fields) = (*ctor, fields.clone());
                let vars: Vec<String> = fields.iter().map(|&f| self.show_param(f, p, depth + 1)).collect();
                self.pattern(ctor, &vars)
            }
            _ => ident(&self.k.locals[id as usize].name),
        }
    }

    fn row(&mut self, r: &mut Rows, rhs: String, extra: Option<String>) {
        let p = r.patterns.clone();
        let args: Vec<String> = r.params.clone().iter().map(|&i| self.show_param(i, &p, 0)).collect();
        let mut args = args.join(r",\allowbreak ");
        // A single tuple argument of a well-founded definition is shown as several arguments.
        if r.params.len() == 1 && args.starts_with('(') && args.ends_with(')') {
            args = args[1..args.len() - 1].to_string();
        }
        let lhs = if r.params.is_empty() { r.name.clone() } else { format!("{}({args})", r.name) };
        let mut cond = r.conditions.clone();
        cond.extend(extra);
        r.rows.push((lhs, rhs, cond.join(r" \text{ and } ")));
    }

    /// Turn the body of a definition into defining equations.
    fn equations(&mut self, body: E, r: &mut Rows, depth: u32) {
        let mut body = self.hb(body);
        if let Term::Lam(..) = self.k.env.t(body) {
            // A branch that is itself a function: its arguments become further parameters.
            while let Term::Lam(n, ty, b, _) = *self.k.env.t(body) {
                let (x, _, rest) = self.open(n, ty, b, None);
                r.params.extend(self.fvar_id(x));
                body = self.hb(rest);
            }
        }
        // Beyond this many cases, the remaining distinctions are written inside the formula.
        if depth > 60 || r.rows.len() > 400 {
            let rhs = if self.k.is_prop(body) { format!(r"\Longleftrightarrow {}", self.logic(body, 0)) } else { self.math(body, 0) };
            return self.row(r, rhs, None);
        }
        let (f, args) = self.k.env.spine(body);
        if let Term::Const(n, us) = *self.k.env.t(f) {
            let name = self.k.env.n(n).to_string();
            if is_wf_helper(&name) || name.contains("match_") || name.ends_with("._f") {
                if let Some(v) = self.k.unfold(n, us) {
                    let b = self.k.beta(v, &args);
                    return self.equations(b, r, depth + 1);
                }
            }
            if name.ends_with(".brecOn") {
                if let Some((inner, major)) = self.brec_body(&name, &args) {
                    if let Term::Lam(nm, ty, b, _) = *self.k.env.t(inner) {
                        self.rec_name = Some(r.name.clone());
                        let (_, _, b) = self.open(nm, ty, b, None);
                        let b = self.k.beta(b, &args[major + 2..]);
                        return self.equations(b, r, depth + 1);
                    }
                }
            }
            // Well-founded recursion: `fix … F x`, where `F x ih` is the body.
            if last_component(&name).starts_with("fix") {
                let two = |t: &Tr, a: E| matches!(t.k.env.t(a), Term::Lam(_, _, b, _) if matches!(t.k.env.t(*b), Term::Lam(..)));
                if let Some(i) = (0..args.len()).find(|&i| two(self, args[i]) && i + 1 < args.len()) {
                    let x = args[i + 1];
                    if let Term::Lam(_, _, b1, _) = *self.k.env.t(args[i]) {
                        let b1 = self.k.env.inst(b1, x);
                        if let Term::Lam(nm, ty, b2, _) = *self.k.env.t(b1) {
                            let (ih, _, b2) = self.open(nm, ty, b2, None);
                            if let Some(ih) = self.fvar_id(ih) {
                                self.rec = Some((ih, r.name.clone()));
                            }
                            let b2 = self.k.beta(b2, &args[i + 2..]);
                            return self.equations(b2, r, depth + 1);
                        }
                    }
                }
            }
            if let Some((_, ctors, major, first, end, false)) = self.elim_shape(&name) {
                if args.len() >= end && !ctors.is_empty() {
                    let subject = args[major];
                    let (head, fields) = self.k.env.spine(subject);
                    if let Term::Const(c, _) = *self.k.env.t(head) {
                        if let Some(ci) = ctors.iter().position(|&k| k == c) {
                            let nf = self.field_count(c);
                            if fields.len() >= nf {
                                let mut a = fields[fields.len() - nf..].to_vec();
                                a.extend_from_slice(&args[end..]);
                                let b = self.k.beta(args[first + ci], &a);
                                return self.equations(b, r, depth + 1);
                            }
                        }
                    }
                    let id = self.fvar_id(subject).filter(|i| r.params.contains(i) || r.patterns.values().any(|p| p.1.contains(i)));
                    let shown = if id.is_none() { self.math(subject, 51) } else { String::new() };
                    for (ci, &ctor) in ctors.iter().enumerate() {
                        let mark = self.mark();
                        let saved_rec = self.rec.clone();
                        let nf = self.field_count(ctor);
                        let mut minor = args[first + ci];
                        let mut want = self.minor_type(f, &args, first + ci);
                        let (mut fields, mut names) = (vec![], vec![]);
                        for _ in 0..nf {
                            let Some((x, _, rest, w)) = self.intro(minor, want) else { break };
                            minor = rest;
                            want = w;
                            if let Some(i) = self.fvar_id(x) {
                                fields.push(i);
                                names.push(ident(&self.k.locals[i as usize].name));
                            }
                        }
                        let (minor, _) = self.specialise(&args[end..], minor, want, false);
                        match id {
                            Some(i) => {
                                r.patterns.insert(i, (ctor, fields));
                                self.equations(minor, r, depth + 1);
                                r.patterns.remove(&i);
                            }
                            None => {
                                let pat = self.pattern(ctor, &names);
                                r.conditions.push(format!("{shown} = {pat}"));
                                self.equations(minor, r, depth + 1);
                                r.conditions.pop();
                            }
                        }
                        self.release(mark);
                        self.rec = saved_rec;
                    }
                    return;
                }
            }
            if !self.user.contains(&n) && (name == "ite" || name == "dite") && args.len() == 5 {
                let c = self.logic(args[1], 0);
                let mut branches = [args[3], args[4]];
                for (i, b) in branches.iter_mut().enumerate() {
                    if name == "dite" {
                        if let Term::Lam(nm, ty, body, _) = *self.k.env.t(*b) {
                            *b = self.open(nm, ty, body, None).2;
                        }
                    }
                    let cond = if i == 0 { c.clone() } else { format!(r"\neg({c})") };
                    r.conditions.push(cond);
                    self.equations(*b, r, depth + 1);
                    r.conditions.pop();
                }
                return;
            }
        }
        let rhs = if self.k.is_prop(body) { format!(r"\Longleftrightarrow {}", self.logic(body, 0)) } else { self.math(body, 0) };
        self.row(r, rhs, None);
    }

    pub fn field_count(&mut self, ctor: N) -> usize {
        let Some(d) = self.k.env.decls.get(&ctor) else { return 0 };
        let Kind::Ctor { params } = d.kind else { return 0 };
        let mut t = d.ty;
        let mut n = 0usize;
        while let Term::Pi(_, _, b, _) = *self.k.env.t(t) {
            n += 1;
            t = b;
        }
        n.saturating_sub(params as usize)
    }
    pub fn minor_type(&mut self, f: E, args: &[E], at: usize) -> E {
        let Ok(mut t) = self.k.infer(f) else { return args[at] };
        for (i, &a) in args.iter().enumerate() {
            if !matches!(self.k.env.t(t), Term::Pi(..)) {
                t = self.k.whnf(t);
            }
            let Term::Pi(_, d, body, _) = *self.k.env.t(t) else { break };
            if i == at {
                return self.hb(d);
            }
            t = self.k.env.inst(body, a);
        }
        args[at]
    }

    /// The sentences introducing the leading binders of `ty`, and what is left of type and value.
    fn hypotheses(&mut self, mut ty: E, mut value: Option<E>) -> (Vec<String>, E, Option<E>, Vec<u32>) {
        let mut lines: Vec<String> = vec![];
        let mut params = vec![];
        let mut group: Option<(Vec<String>, String)> = None;
        let flush = |g: &mut Option<(Vec<String>, String)>, lines: &mut Vec<String>| {
            if let Some((names, set)) = g.take() {
                lines.push(format!(r"Let ${} \in {set}$.", names.join(", ")));
            }
        };
        while let Term::Pi(n, dom, body, bi) = *self.k.env.t(ty) {
            let prop = self.k.is_prop(dom);
            let head = self.k.env.head_const(dom).map(|c| self.k.env.n(c).to_string());
            let decidable = head.as_deref().is_some_and(|h| h.starts_with("Decidable"));
            let is_sort = matches!(self.k.env.t(dom), Term::Sort(_));
            let described = if prop { self.statement(dom) } else if is_sort { String::new() } else { self.math(dom, 0) };
            let name = self.fresh(n, dom);
            let x = self.k.fvar(name.clone(), dom, None);
            ty = self.k.env.inst(body, x);
            value = value.map(|v| match *self.k.env.t(v) {
                Term::Lam(_, _, b, _) => self.k.env.inst(b, x),
                _ => self.k.env.mk(Term::App(v, x)),
            });
            let v = ident(&name);
            if decidable {
                continue;
            }
            if !prop && bi != Bi::Inst && !is_sort {
                params.extend(self.fvar_id(x));
                match &mut group {
                    Some((names, set)) if *set == described => names.push(v),
                    _ => {
                        flush(&mut group, &mut lines);
                        group = Some((vec![v], described));
                    }
                }
                continue;
            }
            flush(&mut group, &mut lines);
            // An instance argument that is a proposition is an assumption like any other.
            if prop && (bi != Bi::Inst || head.as_deref().and_then(class_phrase).is_none()) {
                let t = self.tag(x);
                let that = if described.starts_with('a') { "" } else { "that " };
                lines.push(format!("Assume {that}{described}~({t})."));
            } else if let Term::Sort(l) = *self.k.env.t(dom) {
                let what = self.sort_noun(l);
                lines.push(format!("Let ${v}$ be {what}."));
            } else {
                let (_, a) = self.k.env.spine(dom);
                let phrase = head.as_deref().and_then(class_phrase);
                match (phrase, a.first()) {
                    (Some(p), Some(&carrier)) => {
                        let c = self.math(carrier, 0);
                        lines.push(format!("Assume that ${c}$ is {p}."));
                    }
                    _ => lines.push(format!("Assume given the structure ${described}$.")),
                }
            }
        }
        flush(&mut group, &mut lines);
        (lines, ty, value, params)
    }

    fn warnings(&mut self, n: N) -> String {
        let mut ax = self.k.env.axioms(n);
        // An axiom does not need to be told that it relies on itself.
        let own = self.k.env.n(n).to_string();
        ax.retain(|a| *a != own);
        let mut s = String::new();
        if ax.contains(&"sorryAx") {
            s += "\\textbf{Warning: not proved.} This depends on \\texttt{sorry}, which accepts any statement.\n\n";
        }
        let other: Vec<String> = ax.iter().filter(|a| !["propext", "Classical.choice", "Quot.sound", "sorryAx"].contains(a)).map(|a| format!("\\leanname{{{}}}", text_escape(a))).collect();
        if !other.is_empty() {
            s += &format!("\\textbf{{Note:}} relies on the additional axiom(s) {}.\n\n", other.join(", "));
        }
        s
    }

    /// The LaTeX for one declaration (empty for things covered elsewhere).
    pub fn declaration(&mut self, d: &Decl, statements_only: bool) -> String {
        self.reset();
        let n = d.name;
        let lean = text_escape(&source_name(self.k.env.n(n)));
        match &d.kind {
            Kind::Ctor { .. } | Kind::Rec { .. } | Kind::Quot => return String::new(),
            Kind::Induct { ctors, params, .. } => return self.inductive(d, ctors.clone(), *params),
            _ => {}
        }
        let warn = self.warnings(n);
        let opaque = matches!(d.kind, Kind::Opaque(_));
        if self.k.is_prop(d.ty) {
            let (lines, concl, value, _) = self.hypotheses(d.ty, d.value());
            let env = if matches!(d.kind, Kind::Axiom) { "axiom" } else { "theorem" };
            let s = self.statement(concl);
            let then = if lines.is_empty() { String::new() } else { "Then ".into() };
            let s = if then.is_empty() { capitalise(&s) } else { s };
            let where_ = self.take_where();
            let mut out = format!("\\begin{{{env}}}[\\leanname{{{lean}}}]\\label{{t:{n}}}\n{}\n{then}{s}.{where_}\n\\end{{{env}}}\n{warn}", lines.join("\n"));
            if let Some(owner) = self.is_rule(n) {
                let s = self.symbol(owner);
                out += &format!("\\begin{{proof}}\nThis is one of the rules defining ${s}$.\n\\end{{proof}}\n");
            } else if let Some(v) = value.filter(|_| !statements_only) {
                self.proof(v, concl);
                out += &format!("\\begin{{proof}}\n{}\n\\end{{proof}}\n", self.text());
            }
            return out;
        }
        // A definition.
        let symbol = self.symbol(n);
        if let Some(out) = self.fixed_point(d, &lean, &warn) {
            return out;
        }
        if let Some(out) = self.by_equations(d, &lean, &warn) {
            return out;
        }
        let (lines, rest_ty, value, params) = self.hypotheses(d.ty, d.value());
        let ty = self.math(rest_ty, 0);
        let env = if matches!(d.kind, Kind::Axiom) { "axiom" } else { "definition" };
        let mut out = format!("\\begin{{{env}}}[\\leanname{{{lean}}}]\\label{{t:{n}}}\n{}\n", lines.join("\n"));
        let arity = if params.is_empty() { symbol.clone() } else { format!("{symbol}({})", params.iter().map(|&i| self.var(i)).collect::<Vec<_>>().join(", ")) };
        // The logic knows nothing about an axiom or an opaque constant except its type:
        // whatever value Lean stored to show that the type is inhabited must not be reported.
        let value = value.filter(|_| !opaque);
        let Some(v) = value else {
            let what = match opaque {
                true => format!("Let ${arity}$ be a certain element of ${ty}$. It is \\emph{{opaque}}: nothing about it can be used except that it belongs to ${ty}$."),
                false => format!("We postulate an element ${arity}$ of ${ty}$."),
            };
            let where_ = self.take_where();
            return out + &format!("{what}{where_}\n\\end{{{env}}}\n{warn}");
        };
        if let Some(fields) = self.structure_fields(v) {
            out += &format!("We define ${arity} \\in {ty}$ to be the structure with the following components.\n");
            let mut rows = vec![];
            for (label, value, want) in fields {
                let mark = self.mark();
                let (mut value, mut want, mut args) = (value, want, params.clone());
                loop {
                    let pi = self.as_pi(want);
                    let Term::Pi(..) = *self.k.env.t(pi) else { break };
                    if let Term::Lam(..) = self.k.env.t(value) {
                    } else if args.len() > params.len() + 3 {
                        break;
                    }
                    let Some((x, _, rest, w)) = self.intro(value, want) else { break };
                    args.extend(self.fvar_id(x));
                    value = rest;
                    want = w;
                }
                let name = format!(r"{arity}.\mathsf{{{}}}", crate::latex::math_escape(&label));
                let mut r = Rows { params: args[params.len()..].to_vec(), patterns: HashMap::new(), conditions: vec![], rows: vec![], name };
                if self.k.is_proof(value) {
                    rows.push(format!(r"{} &: \text{{a proof that the required property holds}}", r.name));
                } else {
                    self.equations(value, &mut r, 0);
                    rows.extend(r.rows.iter().map(row_text));
                }
                self.release(mark);
            }
            out += &display(&rows);
            let where_ = self.take_where();
            return out + &format!("{where_}\n\\end{{definition}}\n{warn}");
        }
        out += &format!("We define ${arity} \\in {ty}$ as follows.\n");
        let mut r = Rows { params, patterns: HashMap::new(), conditions: vec![], rows: vec![], name: symbol };
        self.equations(v, &mut r, 0);
        let rows: Vec<String> = r.rows.iter().map(row_text).collect();
        out += &display(&rows);
        let where_ = self.take_where();
        out + &format!("{where_}\n\\end{{definition}}\n{warn}")
    }

    /// A definition given by Lean's own equations. Only the type and structure parameters are
    /// introduced beforehand; every other variable belongs to its equation.
    fn by_equations(&mut self, d: &Decl, lean: &str, warn: &str) -> Option<String> {
        let n = d.name;
        if !matches!(d.kind, Kind::Def(_)) {
            return None;
        }
        self.equation_lemma(n, 0)?;
        // Structures are clearer component by component.
        let mut v = d.value()?;
        while let Term::Lam(_, _, b, _) = *self.k.env.t(v) {
            v = b;
        }
        if let Some(c) = self.k.env.head_const(v) {
            if let Some(Kind::Ctor { .. }) = self.k.env.decls.get(&c).map(|d| &d.kind) {
                if self.is_structure_ctor(c) {
                    return None;
                }
            }
        }
        let symbol = self.symbol(n);
        // Instance assumptions are stated once, before the equations, together with the
        // arguments they speak about. That needs every equation to leave those arguments
        // as plain variables.
        let upto = self.assumption_prefix(d.ty);
        let mut hoist = upto;
        for i in 0.. {
            let Some(lemma) = self.equation_lemma(n, i) else { break };
            if hoist > 0 && !self.leaves_plain(lemma, hoist) {
                hoist = 0;
            }
        }
        let (mut lines, mut shared, mut ty) = (vec![], vec![], d.ty);
        let mut applied: Vec<String> = vec![];
        while let Term::Pi(nm, dom, body, bi) = *self.k.env.t(ty) {
            let sort = match *self.k.env.t(dom) {
                Term::Sort(l) => Some(self.sort_noun(l)),
                _ => None,
            };
            if sort.is_none() && bi != Bi::Inst && shared.len() >= hoist {
                break;
            }
            let prop = sort.is_none() && self.k.is_prop(dom);
            let phrase = self.k.env.head_const(dom).and_then(|c| class_phrase(self.k.env.n(c)));
            let carrier = self.k.env.spine(dom).1.first().copied();
            let described = match (sort, phrase, carrier) {
                (Some(_), ..) => String::new(),
                (None, Some(p), Some(c)) => format!("Assume that ${}$ is {p}.", self.math(c, 0)),
                _ if prop => {
                    let s = self.statement(dom);
                    let that = if s.starts_with('a') { "" } else { "that " };
                    format!("Assume {that}{s}.")
                }
                _ if bi == Bi::Inst => format!("Assume given the structure ${}$.", self.math(dom, 0)),
                _ => String::new(),
            };
            let set = if sort.is_none() && described.is_empty() { self.math(dom, 0) } else { String::new() };
            let (x, name, rest) = self.open(nm, dom, body, None);
            lines.push(match sort {
                Some(noun) => format!("Let ${}$ be {noun}.", ident(&name)),
                None if described.is_empty() => format!(r"Let ${} \in {set}$.", ident(&name)),
                None => described,
            });
            if bi == Bi::Default && !prop {
                applied.push(ident(&name));
            }
            shared.push((x, dom));
            ty = rest;
        }
        let t = self.math(ty, 0);
        let mut rows = vec![];
        for i in 0.. {
            let Some(lemma) = self.equation_lemma(n, i) else { break };
            rows.push(self.equation_row(lemma, &shared, hoist));
        }
        let lines = if lines.is_empty() { String::new() } else { lines.join(" ") + "\n" };
        let body = display(&rows);
        let where_ = self.take_where();
        let head = if applied.is_empty() { symbol } else { format!("{symbol}({})", applied.join(", ")) };
        let mutual = self.mutual_partners(n);
        let mutual = if mutual.is_empty() { String::new() } else { format!(" (simultaneously with {}, by mutual recursion)", mutual.join(", ")) };
        Some(format!(
            "\\begin{{definition}}[\\leanname{{{lean}}}]\\label{{t:{n}}}\n{lines}We define ${head} : {t}$ by the following equations{mutual}.\n{body}{where_}\n\\end{{definition}}\n{warn}"
        ))
    }

    fn is_structure_ctor(&self, c: N) -> bool {
        let Some(d) = self.k.env.decls.get(&c) else { return false };
        let mut t = d.ty;
        while let Term::Pi(_, _, b, _) = *self.k.env.t(t) {
            t = b;
        }
        let Some(owner) = self.k.env.head_const(t) else { return false };
        let single = matches!(self.k.env.decls.get(&owner).map(|d| &d.kind), Some(Kind::Induct { ctors, indices: 0, .. }) if ctors.len() == 1);
        single && !["Prod", "PProd", "MProd", "Sigma", "PSigma", "Subtype", "And", "Fin"].contains(&self.k.env.n(owner))
    }

    /// How many leading arguments there are up to the last instance that is a proposition.
    fn assumption_prefix(&mut self, mut ty: E) -> usize {
        let mark = self.mark();
        let (mut count, mut upto) = (0, 0);
        while let Term::Pi(nm, dom, body, bi) = *self.k.env.t(ty) {
            count += 1;
            if bi == Bi::Inst && self.k.is_prop(dom) {
                upto = count;
            }
            ty = self.open(nm, dom, body, None).2;
        }
        self.release(mark);
        upto
    }

    /// Whether the left side of an equation passes its first `count` variables on unchanged.
    fn leaves_plain(&mut self, mut t: E, count: usize) -> bool {
        let mark = self.mark();
        let mut vars = vec![];
        while let Term::Pi(nm, dom, body, _) = *self.k.env.t(t) {
            let (x, _, rest) = self.open(nm, dom, body, None);
            vars.push(x);
            t = rest;
        }
        let (_, args) = self.k.env.spine(t);
        let plain = args.len() == 3 && vars.len() >= count && {
            let (_, left) = self.k.env.spine(args[1]);
            left.len() >= count && left[..count] == vars[..count]
        };
        self.release(mark);
        plain
    }

    /// The i-th equation, if the export carries it (as `_heddle_eq.f.e0`, …).
    fn equation_lemma(&self, n: N, i: usize) -> Option<E> {
        let full = self.k.env.n(n);
        let base = match full.strip_prefix("_private.").and_then(|r| r.split_once(".0.")) {
            Some((_, name)) => name.to_string(),
            None => full.to_string(),
        };
        let e = self.k.env.lookup_name(&format!("_heddle_eq.{base}.e{i}"))?;
        self.k.env.decls.get(&e).map(|d| d.ty)
    }

    fn equation_row(&mut self, mut t: E, shared: &[(E, E)], hoist: usize) -> String {
        let mark = self.mark();
        let mut conditions = vec![];
        // Instance assumptions that could not be stated beforehand. They are not case distinctions.
        let mut given = vec![];
        let mut next = 0;
        while let Term::Pi(nm, dom, body, bi) = *self.k.env.t(t) {
            // The parameters introduced above are reused.
            if next < shared.len() && (next < hoist || bi == Bi::Inst || matches!(self.k.env.t(dom), Term::Sort(_))) {
                t = self.k.env.inst(body, shared[next].0);
                next += 1;
                continue;
            }
            if self.k.is_prop(dom) {
                let c = self.logic(dom, 0);
                if bi == Bi::Inst { &mut given } else { &mut conditions }.push(c);
            }
            t = self.open(nm, dom, body, None).2;
        }
        let (f, args) = self.k.env.spine(t);
        let is_eq = self.k.env.head_const(f).is_some_and(|c| self.k.env.n(c) == "Eq") && args.len() == 3;
        let row = if is_eq {
            let prop = self.k.is_prop(args[1]);
            let l = if prop { self.logic(args[1], 21) } else { self.math(args[1], 51) };
            let r = if prop { self.logic(args[2], 21) } else { self.math(args[2], 51) };
            let (l, r) = (l, if prop { format!(r"\Longleftrightarrow {r}") } else { r });
            (l, r, conditions.join(r" \text{ and } "))
        } else {
            (self.logic(t, 0), String::new(), conditions.join(r" \text{ and } "))
        };
        self.release(mark);
        let mut row = row;
        if !given.is_empty() {
            let side = if row.1.is_empty() { &mut row.0 } else { &mut row.1 };
            *side += &format!(r" \quad (\text{{given }} {})", given.join(r" \text{ and } "));
        }
        if row.1.starts_with(r"\Longleftrightarrow") {
            let c = if row.2.is_empty() { String::new() } else { format!(r" && \text{{if }} {}", row.2) };
            return format!("{} &{}{c}", row.0, row.1);
        }
        row_text(&row)
    }

    /// Predicates declared with `inductive_fixpoint` / `coinductive_fixpoint` (or `coinductive`):
    /// described by their rules, since the unfolding equation alone does not determine them.
    fn fixed_point(&mut self, d: &Decl, lean: &str, warn: &str) -> Option<String> {
        let n = d.name;
        let full = self.k.env.n(n).to_string();
        let functor = self.k.env.lookup_name(&format!("{full}._functor"))?;
        let value = d.value()?;
        let Kind::Induct { ctors, params, .. } = self.k.env.decls.get(&functor)?.kind.clone() else { return None };
        let (mut todo, mut seen, mut greatest) = (vec![value], HashSet::new(), false);
        while let Some(e) = todo.pop() {
            if !seen.insert(e) {
                continue;
            }
            match *self.k.env.t(e) {
                Term::Const(c, _) => greatest |= self.k.env.n(c).contains("ReverseImplication"),
                Term::App(f, a) => todo.extend([f, a]),
                Term::Lam(_, t, b, _) | Term::Pi(_, t, b, _) => todo.extend([t, b]),
                _ => {}
            }
        }
        let symbol = self.symbol(n);
        let mut rules = vec![];
        for c in ctors {
            let mark = self.mark();
            let mut t = self.k.env.decls.get(&c)?.ty;
            // The first parameter of the functor is the predicate being defined.
            for i in 0..params {
                let Term::Pi(nm, dom, body, _) = *self.k.env.t(t) else { return None };
                if i == 0 {
                    let us = self.k.env.level_list(vec![]);
                    let me = self.k.env.mk(Term::Const(n, us));
                    t = self.k.env.inst(body, me);
                } else {
                    t = self.open(nm, dom, body, None).2;
                }
            }
            let t = self.own_rule(t, functor, n);
            let rule = self.logic(t, 0);
            rules.push(format!("\\item ${rule}$"));
            self.release(mark);
        }
        let kind = if greatest { ("greatest", "coinductively") } else { ("least", "inductively") };
        let where_ = self.take_where();
        Some(format!(
            "\\begin{{definition}}[\\leanname{{{lean}}}]\\label{{t:{n}}}\nThe predicate ${symbol}$ is defined {}: it is the {} predicate for which each instance is justified by one of the following rules{}.\n\\begin{{itemize}}\n{}\n\\end{{itemize}}{where_}\n\\end{{definition}}\n{warn}",
            kind.1,
            kind.0,
            if greatest { " (derivations may be infinite)" } else { "" },
            rules.join("\n")
        ))
    }

    /// In the conclusion of a rule, `P._functor P a` is read as `P a`.
    fn own_rule(&mut self, t: E, functor: N, me: N) -> E {
        if let Term::Pi(nm, dom, body, bi) = *self.k.env.t(t) {
            let body = self.own_rule(body, functor, me);
            return self.k.env.mk(Term::Pi(nm, dom, body, bi));
        }
        let (f, args) = self.k.env.spine(t);
        if self.k.env.head_const(f) == Some(functor) && !args.is_empty() {
            let us = self.k.env.level_list(vec![]);
            let c = self.k.env.mk(Term::Const(me, us));
            return self.k.env.app(c, &args[1..]);
        }
        t
    }

    /// Is this theorem one of the rules of a fixed-point predicate? Its proof is Lean bookkeeping.
    fn is_rule(&self, n: N) -> Option<N> {
        let (owner, rule) = self.k.env.n(n).rsplit_once('.')?;
        self.k.env.lookup_name(&format!("{owner}._functor.{rule}"))?;
        self.k.env.lookup_name(owner)
    }

    /// If `v` builds a structure: (field name, value, field type) for every field.
    fn structure_fields(&mut self, v: E) -> Option<Vec<(String, E, E)>> {
        let v = self.hb(v);
        let (f, args) = self.k.env.spine(v);
        let Term::Const(c, _) = *self.k.env.t(f) else { return None };
        let d = self.k.env.decls.get(&c)?;
        let Kind::Ctor { params } = d.kind else { return None };
        let mut t = d.ty;
        let mut names = vec![];
        while let Term::Pi(n, _, b, _) = *self.k.env.t(t) {
            names.push(crate::tex::clean_binder(self.k.env.n(n)));
            t = b;
        }
        let owner = self.k.env.head_const(t)?;
        let single = matches!(&self.k.env.decls.get(&owner)?.kind, Kind::Induct { ctors, indices: 0, .. } if ctors.len() == 1);
        let pairlike = ["Prod", "PProd", "MProd", "Sigma", "PSigma", "Subtype", "And", "Fin"].contains(&self.k.env.n(owner));
        if !single || pairlike || args.len() != names.len() || args.len() <= params as usize {
            return None;
        }
        let mut out = vec![];
        for i in params as usize..args.len() {
            let want = self.minor_type(f, &args, i);
            out.push((names[i].clone(), args[i], want));
        }
        Some(out)
    }

    fn inductive(&mut self, d: &Decl, ctors: Vec<N>, params: u32) -> String {
        let n = d.name;
        let lean = text_escape(&source_name(self.k.env.n(n)));
        let symbol = self.symbol(n);
        let (mut intro, mut shared) = (vec![], vec![]);
        let mut applied: Vec<String> = vec![];
        let mark_params = self.mark();
        // The parameters are introduced once, for all constructors.
        let mut ty = d.ty;
        for _ in 0..params {
            let Term::Pi(nm, dom, body, _) = *self.k.env.t(ty) else { break };
            let prop = self.k.is_prop(dom);
            let described = if prop { self.statement(dom) } else { String::new() };
            let sort = match *self.k.env.t(dom) {
                Term::Sort(l) => Some(self.sort_noun(l)),
                _ => None,
            };
            let explicit = matches!(self.k.env.t(ty), Term::Pi(_, _, _, Bi::Default));
            let set = if prop || sort.is_some() { String::new() } else { self.math(dom, 0) };
            let (x, name, rest) = self.open(nm, dom, body, None);
            let v = ident(&name);
            intro.push(match (prop, sort) {
                (true, _) => format!("Assume that {described}."),
                (_, Some(noun)) => format!("Let ${v}$ be {noun}."),
                _ => format!(r"Let ${v} \in {set}$."),
            });
            if explicit && !prop {
                applied.push(v);
            }
            shared.push(x);
            ty = rest;
        }
        let intro = if intro.is_empty() { String::new() } else { intro.join(" ") + "\n" };
        let applied = if applied.is_empty() { symbol.clone() } else { format!("{symbol}({})", applied.join(", ")) };
        if let Some(fields) = self.structure_type(n, &ctors, &shared, ty) {
            self.release(mark_params);
            let where_ = self.take_where();
            return format!("\\begin{{definition}}[\\leanname{{{lean}}}]\\label{{t:{n}}}\n{intro}{} ${applied}$ consists of the following components, and two are equal if their components are.\n\\begin{{itemize}}\n{}\n\\end{{itemize}}{where_}\n\\end{{definition}}\n", fields.0, fields.1.join("\n"));
        }
        let mut items = vec![];
        for c in ctors {
            let mut t = self.k.env.decls[&c].ty;
            let mark = self.mark();
            for &x in &shared {
                if let Term::Pi(_, _, body, _) = *self.k.env.t(t) {
                    t = self.k.env.inst(body, x);
                }
            }
            let cs = self.symbol(c);
            let ts = if self.k.is_prop(t) { self.logic(t, 0) } else { self.math(t, 0) };
            items.push(format!("\\item ${cs} : {ts}$"));
            self.release(mark);
        }
        let body = if items.is_empty() {
            "It has no elements.".to_string()
        } else {
            format!("It is generated by the following constructors: every element arises from exactly one of them, in exactly one way.\n\\begin{{itemize}}\n{}\n\\end{{itemize}}", items.join("\n"))
        };
        // A proposition has no distinct "elements": say what its rules mean instead.
        let mut end = d.ty;
        while let Term::Pi(_, _, b, _) = *self.k.env.t(end) {
            end = b;
        }
        let predicate = matches!(*self.k.env.t(end), Term::Sort(l) if matches!(self.k.env.levels[l as usize], Level::Zero));
        let body = if predicate && !items.is_empty() {
            format!("It holds in exactly those instances that can be derived by the following rules, and in no others (derivations are well-founded).\n\\begin{{itemize}}\n{}\n\\end{{itemize}}", items.join("\n"))
        } else {
            body
        };
        let kind = if predicate { "predicate" } else { "type" };
        let where_ = self.take_where();
        let mutual = self.mutual_partners(n);
        let mutual = if mutual.is_empty() { String::new() } else { format!(", defined simultaneously with {}", mutual.join(", ")) };
        format!("\\begin{{definition}}[\\leanname{{{lean}}}]\\label{{t:{n}}}\n{intro}The inductive {kind} ${applied}${mutual}. {body}{where_}\n\\end{{definition}}\n")
    }

    /// A structure that is not recursive or indexed: the sentence opening it and its fields.
    fn structure_type(&mut self, n: N, ctors: &[N], shared: &[E], sort: E) -> Option<(&'static str, Vec<String>)> {
        let [c] = ctors else { return None };
        if !matches!(*self.k.env.t(sort), Term::Sort(l) if !matches!(self.k.env.levels[l as usize], Level::Zero)) {
            return None;
        }
        let mut t = self.k.env.decls.get(c)?.ty;
        for &x in shared {
            let Term::Pi(_, _, body, _) = *self.k.env.t(t) else { return None };
            t = self.k.env.inst(body, x);
        }
        let mut items = vec![];
        let mark = self.mark();
        while let Term::Pi(nm, dom, body, _) = *self.k.env.t(t) {
            let raw = crate::tex::clean_binder(self.k.env.n(nm));
            // Recursive or unnamed fields are clearer as constructor arguments.
            if raw.is_empty() || self.mentions(dom, n) {
                self.release(mark);
                return None;
            }
            let label = format!(r"\mathsf{{{}}}", crate::latex::math_escape(&raw));
            items.push(if self.k.is_prop(dom) {
                format!("\\item ${label}$: a proof that ${}$", self.logic(dom, 0))
            } else {
                format!(r"\item ${label} : {}$", self.math(dom, 0))
            });
            t = self.open(nm, dom, body, None).2;
        }
        self.release(mark);
        (!items.is_empty()).then_some(("An element of", items))
    }

    fn sort_noun(&self, l: L) -> &'static str {
        match self.k.env.levels[l as usize] {
            Level::Zero => "a proposition",
            Level::Succ(_) => "a type",
            _ => "a type (or a proposition)",
        }
    }

    /// What the declaration `n` mentions among the user's constants.
    fn user_references(&self, n: N) -> Vec<N> {
        let mut roots = vec![];
        if let Some(d) = self.k.env.decls.get(&n) {
            match &d.kind {
                Kind::Induct { ctors, .. } => roots.extend(ctors.iter().filter_map(|c| self.k.env.decls.get(c)).map(|c| c.ty)),
                _ => {
                    for i in 0.. {
                        let Some(e) = self.equation_lemma(n, i) else { break };
                        roots.push(e);
                    }
                }
            }
        }
        let (mut todo, mut seen, mut found) = (roots, HashSet::new(), vec![]);
        while let Some(e) = todo.pop() {
            if !seen.insert(e) {
                continue;
            }
            match *self.k.env.t(e) {
                Term::Const(c, _) if c != n && self.user.contains(&c) => found.push(c),
                Term::App(f, a) => todo.extend([f, a]),
                Term::Lam(_, t, b, _) | Term::Pi(_, t, b, _) => todo.extend([t, b]),
                _ => {}
            }
        }
        found.sort_unstable();
        found.dedup();
        found
    }

    /// The other constants that refer back to `n`: they were defined together with it.
    fn mutual_partners(&mut self, n: N) -> Vec<String> {
        let partners: Vec<N> = self.user_references(n).into_iter().filter(|&m| self.user_references(m).contains(&n)).collect();
        partners.into_iter().map(|m| format!("${}$", self.symbol(m))).collect()
    }

    fn mentions(&self, e: E, n: N) -> bool {
        let (mut todo, mut seen) = (vec![e], HashSet::new());
        while let Some(e) = todo.pop() {
            if !seen.insert(e) {
                continue;
            }
            match *self.k.env.t(e) {
                Term::Const(c, _) if c == n => return true,
                Term::App(f, a) => todo.extend([f, a]),
                Term::Lam(_, t, b, _) | Term::Pi(_, t, b, _) => todo.extend([t, b]),
                _ => {}
            }
        }
        false
    }

    /// Statements of everything the proofs referred to, then the meaning of each symbol.
    pub fn appendix(&mut self, out: &mut dyn std::io::Write) -> std::io::Result<()> {
        if !self.cites.is_empty() {
            writeln!(out, "\\appendix\n\\section{{Results used without proof here}}")?;
        }
        let mut i = 0;
        while i < self.cites.len() {
            let n = self.cites[i];
            i += 1;
            self.reset();
            let Some(d) = self.k.env.decls.get(&n).cloned() else { continue };
            let lean = text_escape(&source_name(self.k.env.n(n)));
            let (lines, concl, _, _) = self.hypotheses(d.ty, None);
            let s = self.statement(concl);
            let s = if lines.is_empty() { capitalise(&s) } else { format!("Then {s}") };
            let where_ = self.take_where();
            writeln!(out, "\\begin{{lemma}}[\\leanname{{{lean}}}]\\label{{l:{n}}}\n{}\n{s}.{where_}\n\\end{{lemma}}", lines.join("\n"))?;
        }
        let mut library: Vec<(String, String)> = self
            .symbol_of
            .iter()
            .filter(|(n, _)| !self.is_users(**n) && !crate::proof::is_aux(self.k.env.n(**n)))
            .map(|(&n, s)| (self.k.env.n(n).to_string(), s.clone()))
            .collect();
        library.sort();
        if !library.is_empty() {
            writeln!(out, "\\section{{Notation from the library}}\n\\begin{{itemize}}")?;
            for (name, s) in library {
                writeln!(out, "\\item ${s}$ --- \\leanname{{{}}}", text_escape(&name))?;
            }
            writeln!(out, "\\end{{itemize}}")?;
        }
        Ok(())
    }
}

/// Short equations are aligned in a display; long ones are set as paragraphs, where TeX can
/// break them across lines and pages.
fn display(rows: &[String]) -> String {
    if rows.iter().all(|r| r.len() <= 160 && !r.contains(r"\begin{cases}") && !r.contains(r"\begin{array}")) && rows.len() <= 30 {
        return format!("\\begin{{align*}}\n{}\n\\end{{align*}}\n", rows.join(" \\\\\n"));
    }
    rows.iter().map(|r| format!("\\par ${}$\n", r.replace("&=", "=").replace("&&", r"\quad ").replace("&:", ":").replace(r"&\Longleftrightarrow", r"\Longleftrightarrow"))).collect()
}

fn row_text((l, rhs, c): &(String, String, String)) -> String {
    let rel = if rhs.starts_with(r"\Longleftrightarrow") { "&" } else { "&= " };
    if c.is_empty() { format!("{l} {rel}{rhs}") } else { format!("{l} {rel}{rhs} && \\text{{if }} {c}") }
}

/// `_private.Some.Module.0.foo` is how Lean stores the private declaration `foo`.
fn source_name(full: &str) -> String {
    let full = &full.replace(['«', '»'], "");
    match full.strip_prefix("_private.").and_then(|r| r.split_once(".0.")) {
        Some((_, name)) => format!("{name} (private)"),
        None => full.to_string(),
    }
}

pub fn is_wf_helper(name: &str) -> bool {
    name.ends_with("._unary") || name.ends_with("._mutual")
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) if f.is_lowercase() => f.to_uppercase().chain(c).collect(),
        // A sentence should not begin with a formula.
        Some('$') => format!("We have {s}"),
        _ => s.to_string(),
    }
}

