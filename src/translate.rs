//! From a loaded export to the documents.

use crate::env::*;
use crate::{doc, latex, proof, tex};
use std::collections::{HashMap, HashSet};
use std::io::{BufWriter, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

/// One pair of output files and the declarations that go into them.
/// An empty list of names means every theorem of the export.
pub struct Document {
    pub tex: Option<String>,
    pub exact: Option<String>,
    pub names: Vec<String>,
}

#[derive(Default, Clone)]
pub struct Options {
    pub statements: bool,
    pub expand_automation: bool,
}

/// Add constructors of requested inductives and the compiler-made helpers they refer to.
fn closure(env: &Env, mut targets: Vec<N>) -> Vec<N> {
    let mut have: HashSet<N> = targets.iter().copied().collect();
    let mut i = 0;
    while i < targets.len() {
        let d = &env.decls[&targets[i]];
        i += 1;
        let mut new = vec![];
        if let Kind::Induct { ctors, .. } = &d.kind {
            new.extend(ctors.iter().copied());
        }
        let mut terms = vec![d.ty];
        terms.extend(d.value());
        let mut seen = HashSet::new();
        while let Some(e) = terms.pop() {
            if !seen.insert(e) {
                continue;
            }
            match *env.t(e) {
                Term::Const(c, _) if proof::is_aux(env.n(c)) || doc::is_wf_helper(env.n(c)) => new.push(c),
                Term::App(f, a) => terms.extend([f, a]),
                Term::Lam(_, t, b, _) | Term::Pi(_, t, b, _) => terms.extend([t, b]),
                Term::Let(_, t, v, b) => terms.extend([t, v, b]),
                Term::Proj(_, _, x) => terms.push(x),
                _ => {}
            }
        }
        for n in new {
            if env.decls.contains_key(&n) && have.insert(n) {
                targets.push(n);
            }
        }
    }
    targets
}

fn exact_declaration(tr: &mut tex::Tr, d: &Decl, statements: bool, out: &mut dyn Write) -> std::io::Result<()> {
    let name = tr.k.env.n(d.name).to_string();
    writeln!(out, "## Declaration `{name}`\n")?;
    let ax = tr.k.env.axioms(d.name);
    if ax.contains(&"sorryAx") {
        writeln!(out, "**WARNING: NOT PROVED.** This depends on `sorry`.\n")?;
    }
    writeln!(out, "Axioms used: {}.\n", if ax.is_empty() { "none".to_string() } else { ax.join(", ") })?;
    let ps: Vec<&str> = d.level_params.iter().map(|&p| tr.k.env.n(p)).collect();
    if !ps.is_empty() {
        writeln!(out, "Universe parameters: {}.\n", ps.join(", "))?;
    }
    writeln!(out, "```text")?;
    let mut ids = HashMap::new();
    let t = tr.exact(d.ty, &mut ids, out)?;
    writeln!(out, "The type (statement) of {name} is [{t}].")?;
    if let Some(v) = d.value().filter(|_| !statements) {
        let v = tr.exact(v, &mut ids, out)?;
        writeln!(out, "The value (proof or definition) of {name} is [{v}].")?;
    }
    writeln!(out, "```\n")
}

fn create(path: &str) -> Result<BufWriter<Box<dyn Write>>, String> {
    let f = std::fs::File::create(path).map_err(|e| format!("{path}: {e}"))?;
    Ok(BufWriter::new(Box::new(f)))
}

/// Writes the documents. `written_by_user` lists every declaration the author wrote, so that
/// their notation is never mistaken for the library's.
pub fn translate(env: Env, documents: &[Document], written_by_user: &[String], o: &Options) -> Result<(), String> {
    let io = |e: std::io::Error| e.to_string();
    let mut all_names = written_by_user.to_vec();
    for d in documents {
        all_names.extend(d.names.iter().cloned());
    }
    let restricted = documents.iter().any(|d| !d.names.is_empty());
    let user: HashSet<N> = all_names.iter().filter_map(|s| env.lookup_name(s)).collect();
    let version = env.lean_version.clone();
    let mut tr = tex::Tr::new(env, user, o.expand_automation);
    let mut failed = vec![];
    let mut missing = vec![];
    let position: HashMap<N, usize> = tr.k.env.order.iter().enumerate().map(|(i, &n)| (n, i)).collect();

    for d in documents {
        let (tex_path, exact_path, names) = (&d.tex, &d.exact, &d.names);
        let targets: Vec<N> = if !restricted {
            tr.k.env.order.iter().copied().filter(|&n| matches!(tr.k.env.decls[&n].kind, Kind::Thm(_)) && !tr.k.env.n(n).starts_with("_heddle_eq.")).collect()
        } else {
            let mut wanted = vec![];
            for s in names {
                match tr.k.env.lookup_name(s).filter(|n| tr.k.env.decls.contains_key(n)) {
                    Some(n) => wanted.push(n),
                    None => missing.push(s.clone()),
                }
            }
            // Dependency order, so that everything is stated before it is used.
            wanted.sort_by_key(|n| position.get(n).copied());
            wanted.dedup();
            wanted
        };

        if let Some(path) = exact_path {
            let mut out = create(path)?;
            writeln!(out, "<!-- exact translation from Lean {version} -->\n").map_err(io)?;
            for n in closure(&tr.k.env, targets.clone()) {
                let d = tr.k.env.decls[&n].clone();
                exact_declaration(&mut tr, &d, o.statements, &mut out).map_err(io)?;
            }
            out.flush().map_err(io)?;
        }

        if tex_path.is_some() || exact_path.is_none() {
            let mut out = match tex_path {
                Some(p) => create(p)?,
                None => BufWriter::new(Box::new(std::io::stdout()) as Box<dyn Write>),
            };
            // Every document has its own appendix and notation.
            tr.new_document(targets.iter().copied().collect());
            write!(out, "% translated from Lean {version}\n{}{}", doc::PREAMBLE, doc::CONVENTIONS).map_err(io)?;
            writeln!(out, "\\section*{{Results}}").map_err(io)?;
            for &n in &targets {
                let d = tr.k.env.decls[&n].clone();
                // One declaration that trips the translator must not lose the rest.
                match catch_unwind(AssertUnwindSafe(|| tr.declaration(&d, o.statements))) {
                    Ok(s) => writeln!(out, "{s}").map_err(io)?,
                    Err(_) => {
                        let name = tr.k.env.n(n).to_string();
                        writeln!(out, "\\textbf{{TRANSLATION FAILED for \\texttt{{{}}}.}}\\label{{t:{n}}}\n", latex::text_escape(&name)).map_err(io)?;
                        failed.push(name);
                    }
                }
            }
            if catch_unwind(AssertUnwindSafe(|| tr.appendix(&mut out))).map(|r| r.map_err(io)).unwrap_or_else(|_| Err("the appendix failed".into())).is_err() {
                failed.push("appendix".into());
            }
            writeln!(out, "\\end{{document}}").map_err(io)?;
            out.flush().map_err(io)?;
        }
    }

    if !failed.is_empty() {
        return Err(format!("failed to translate: {}", failed.join(", ")));
    }
    // A private declaration that nothing uses is not part of the export.
    let (unused, missing): (Vec<String>, Vec<String>) = missing.into_iter().partition(|s| s.starts_with("_private."));
    if !unused.is_empty() {
        eprintln!("note: {} unused private declaration(s) are not in the export and were skipped: {}", unused.len(), unused.join(", "));
    }
    if !missing.is_empty() {
        return Err(format!("not found in the export: {}", missing.join(", ")));
    }
    Ok(())
}

