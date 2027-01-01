//! Exact mode: one numbered sentence per node of the kernel term, nothing hidden.
//! The sentences determine the term completely, so no information is lost.

use crate::env::*;
use crate::tex::Tr;
use std::collections::HashMap;

impl Tr {
    fn children(&self, e: E) -> Vec<E> {
        match *self.k.env.t(e) {
            Term::App(f, a) => vec![f, a],
            Term::Lam(_, t, b, _) | Term::Pi(_, t, b, _) => vec![t, b],
            Term::Let(_, t, v, b) => vec![t, v, b],
            Term::Proj(_, _, x) => vec![x],
            _ => vec![],
        }
    }

    /// Writes the nodes of `root` that have not been written yet and returns its number.
    pub fn exact(&mut self, root: E, ids: &mut HashMap<E, usize>, out: &mut dyn std::io::Write) -> std::io::Result<usize> {
        // Explicit stack: proof terms can be far deeper than the call stack likes.
        let mut stack = vec![root];
        while let Some(&e) = stack.last() {
            if ids.contains_key(&e) {
                stack.pop();
                continue;
            }
            let todo: Vec<E> = self.children(e).into_iter().filter(|c| !ids.contains_key(c)).collect();
            if !todo.is_empty() {
                stack.extend(todo.into_iter().rev());
                continue;
            }
            stack.pop();
            let id = ids.len() + 1;
            let kind = |bi: Bi| match bi {
                Bi::Default => "explicit",
                Bi::Implicit => "implicit",
                Bi::Strict => "strict implicit",
                Bi::Inst => "instance",
            };
            let env = &self.k.env;
            let text = match env.t(e) {
                Term::BVar(i) => format!("the variable bound {i} binders out (0 = nearest)"),
                Term::FVar(_) => unreachable!("exact mode never opens binders"),
                Term::Sort(l) => format!("the universe Sort {}", self.level(*l)),
                Term::Const(n, us) => {
                    let us: Vec<String> = env.us(*us).iter().map(|&u| self.level(u)).collect();
                    if us.is_empty() {
                        format!("the constant {}", env.n(*n))
                    } else {
                        format!("the constant {} at universe levels ({})", env.n(*n), us.join(", "))
                    }
                }
                Term::App(f, a) => format!("[{}] applied to [{}]", ids[f], ids[a]),
                Term::Lam(n, t, b, bi) => format!("the function of one {} argument {:?} of type [{}], returning [{}]", kind(*bi), env.n(*n), ids[t], ids[b]),
                Term::Pi(n, t, b, bi) => format!("for every {} argument {:?} of type [{}], the type [{}]", kind(*bi), env.n(*n), ids[t], ids[b]),
                Term::Let(n, t, v, b) => format!("letting {:?} of type [{}] be [{}], the term [{}]", env.n(*n), ids[t], ids[v], ids[b]),
                Term::Proj(s, i, x) => format!("field number {i} (counting from 0) of the {} structure [{}]", env.n(*s), ids[x]),
                Term::Nat(s) => format!("the natural number literal {}", env.lit(*s)),
                Term::Str(s) => format!("the string literal {:?}", env.lit(*s)),
            };
            writeln!(out, "[{id}] {text}.")?;
            ids.insert(e, id);
        }
        Ok(ids[&root])
    }
}
