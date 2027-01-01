//! Running Lean: compile what the user points at, then export it for translation.

use crate::env::Env;
use crate::translate::{translate, Document, Options};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsString;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The Lean program that lists the author's declarations and records their defining equations.
const GATHER: &str = include_str!("../tools/Gather.lean");

/// Longest list of names handed to `leanexport` at once (Windows limits command lines).
const ARGUMENT_LIMIT: usize = if cfg!(windows) { 24_000 } else { 100_000 };

pub struct Request {
    pub input: PathBuf,
    pub out_dir: PathBuf,
    pub exact: bool,
    pub build: bool,
    pub only: Vec<String>,
    pub options: Options,
}

/// Everything needed to call Lean for one project.
struct Lean {
    /// Where commands run, so that `elan` selects the project's toolchain.
    dir: PathBuf,
    lean: PathBuf,
    export: PathBuf,
    path: OsString,
}

#[derive(Default)]
struct Listing {
    /// module -> declarations the author wrote there
    modules: Vec<(String, Vec<String>)>,
    /// declaration -> names of its recorded equations
    equations: HashMap<String, Vec<String>>,
}

/// A directory of our own for intermediate files, removed when done.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Scratch, String> {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let p = std::env::temp_dir().join(format!("heddle-{}-{nanos}", std::process::id()));
        std::fs::create_dir(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        Ok(Scratch(p))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn output(c: &mut Command) -> Result<String, String> {
    let what = format!("{c:?}");
    let o = c.stderr(Stdio::inherit()).output().map_err(|e| format!("cannot run {what}: {e}\nIs Lean installed (https://lean-lang.org/install/)?"))?;
    if !o.status.success() {
        return Err(format!("{}{what} failed", String::from_utf8_lossy(&o.stdout)));
    }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}

/// The nearest enclosing directory with a Lake configuration.
fn lake_root(from: &Path) -> Option<PathBuf> {
    from.ancestors().find(|d| d.join("lakefile.toml").is_file() || d.join("lakefile.lean").is_file()).map(Path::to_path_buf)
}

fn files_under(dir: &Path, extension: &str, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let p = entry.map_err(|e| e.to_string())?.path();
        let hidden = p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'));
        if p.is_dir() && !hidden {
            files_under(&p, extension, out)?;
        } else if p.extension().is_some_and(|x| x == extension) && !hidden {
            out.push(p);
        }
    }
    Ok(())
}

fn module_name(root: &Path, file: &Path) -> Option<String> {
    let rel = file.strip_prefix(root).ok()?.with_extension("");
    Some(rel.iter().map(|c| c.to_string_lossy()).collect::<Vec<_>>().join("."))
}

fn imports_of(file: &Path) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(text
        .lines()
        .filter_map(|l| {
            let mut words = l.split_whitespace().skip_while(|&w| matches!(w, "public" | "meta" | "private"));
            (words.next() == Some("import")).then(|| words.find(|&w| w != "all").map(String::from)).flatten()
        })
        .collect())
}

/// Loose files (no Lake project): compile `targets` and what they import, dependencies first.
fn compile_loose(lean: &Lean, root: &Path, sources: &BTreeMap<String, PathBuf>, targets: &[String], out: &Path) -> Result<(), String> {
    fn visit(m: &str, sources: &BTreeMap<String, PathBuf>, seen: &mut HashSet<String>, order: &mut Vec<String>) -> Result<(), String> {
        if !seen.insert(m.to_string()) {
            return Ok(());
        }
        if let Some(file) = sources.get(m) {
            for i in imports_of(file)? {
                visit(&i, sources, seen, order)?;
            }
            order.push(m.to_string());
        }
        Ok(())
    }
    let (mut seen, mut order) = (HashSet::new(), vec![]);
    for t in targets {
        visit(t, sources, &mut seen, &mut order)?;
    }
    for m in order {
        eprintln!("compiling {m}");
        let olean = out.join(m.replace('.', "/")).with_extension("olean");
        std::fs::create_dir_all(olean.parent().unwrap_or(out)).map_err(|e| e.to_string())?;
        let said = output(Command::new(&lean.lean).current_dir(&lean.dir).env("LEAN_PATH", &lean.path).arg("-R").arg(root).arg("-o").arg(&olean).arg(&sources[&m]))?;
        eprint!("{said}");
    }
    Ok(())
}

fn toolchain(dir: &Path) -> Result<(PathBuf, PathBuf), String> {
    let prefix = output(Command::new("lean").current_dir(dir).arg("--print-prefix"))?;
    let bin = PathBuf::from(prefix.trim()).join("bin");
    let exe = |n: &str| bin.join(format!("{n}{}", std::env::consts::EXE_SUFFIX));
    if !exe("leanexport").is_file() {
        return Err(format!("this Lean toolchain has no `leanexport` ({}).\nHeddle needs Lean 4.35.0 or newer: put e.g. `leanprover/lean4:v4.35.0` in the file `lean-toolchain`.", bin.display()));
    }
    Ok((exe("lean"), exe("leanexport")))
}

fn join_paths(first: &Path, rest: Option<OsString>) -> Result<OsString, String> {
    let mut all = vec![first.to_path_buf()];
    if let Some(r) = rest {
        all.extend(std::env::split_paths(&r));
    }
    std::env::join_paths(all).map_err(|e| e.to_string())
}

/// Compile what was asked for; returns the toolchain and the modules to translate.
fn prepare(r: &Request, scratch: &Path) -> Result<(Lean, Vec<String>), String> {
    let input = std::path::absolute(&r.input).map_err(|e| e.to_string())?;
    let is_file = input.is_file();
    if !is_file && !input.is_dir() {
        return Err(format!("{} does not exist", r.input.display()));
    }
    let here = if is_file { input.parent().unwrap_or(Path::new("/")).to_path_buf() } else { input.clone() };
    let project = lake_root(&here);
    let dir = project.clone().unwrap_or_else(|| here.clone());
    let (lean_exe, export) = toolchain(&dir)?;
    let mut lean = Lean { dir: dir.clone(), lean: lean_exe, export, path: join_paths(scratch, std::env::var_os("LEAN_PATH"))? };

    if project.is_some() {
        if r.build && !is_file {
            eprintln!("building the project (lake build)");
            let status = Command::new("lake").current_dir(&dir).arg("build").status().map_err(|e| format!("cannot run lake: {e}"))?;
            if !status.success() {
                return Err("`lake build` failed: the project must compile before it can be translated".into());
            }
        }
        if is_file {
            // `lake lean` builds whatever the file imports, then compiles the file itself.
            let module = input.file_stem().map(|s| s.to_string_lossy().into_owned()).ok_or("bad file name")?;
            eprintln!("compiling {module}");
            let status = Command::new("lake")
                .current_dir(&dir)
                .arg("lean")
                .arg(&input)
                .arg("--")
                .arg("-o")
                .arg(scratch.join(format!("{module}.olean")))
                .status()
                .map_err(|e| format!("cannot run lake: {e}"))?;
            if !status.success() {
                return Err(format!("{} does not compile", r.input.display()));
            }
        }
        // `lake env` without a command prints the environment it would set.
        let env = output(Command::new("lake").current_dir(&dir).arg("env"))?;
        let lake_path = env.lines().find_map(|l| l.strip_prefix("LEAN_PATH=")).map(OsString::from);
        lean.path = join_paths(scratch, lake_path)?;
        let modules = if is_file {
            vec![input.file_stem().map(|s| s.to_string_lossy().into_owned()).ok_or("bad file name")?]
        } else {
            let built = dir.join(".lake").join("build").join("lib").join("lean");
            let mut files = vec![];
            if built.is_dir() {
                files_under(&built, "olean", &mut files)?;
            }
            let mut m: Vec<String> = files.iter().filter_map(|f| module_name(&built, f)).collect();
            m.sort();
            m
        };
        if modules.is_empty() {
            return Err("nothing was built: check the default targets of the Lake project".into());
        }
        return Ok((lean, modules));
    }

    let mut files = vec![];
    files_under(&here, "lean", &mut files)?;
    let sources: BTreeMap<String, PathBuf> = files.into_iter().filter_map(|f| Some((module_name(&here, &f)?, f))).collect();
    let targets: Vec<String> = if is_file {
        vec![input.file_stem().map(|s| s.to_string_lossy().into_owned()).ok_or("bad file name")?]
    } else {
        sources.keys().cloned().collect()
    };
    if targets.is_empty() {
        return Err(format!("no .lean files in {}", here.display()));
    }
    compile_loose(&lean, &here, &sources, &targets, scratch)?;
    Ok((lean, targets))
}

/// Run the gathering program over `modules`, writing `HeddleEquations.olean` into `scratch`.
fn gather(lean: &Lean, modules: &[String], scratch: &Path) -> Result<Listing, String> {
    let program = scratch.join("HeddleGather.lean");
    std::fs::write(&program, GATHER).map_err(|e| e.to_string())?;
    let said = output(
        Command::new(&lean.lean).current_dir(&lean.dir).env("LEAN_PATH", &lean.path).arg("--run").arg(&program).arg(scratch.join("HeddleEquations.olean")).args(modules),
    )?;
    let mut listing = Listing::default();
    let mut at: HashMap<String, usize> = HashMap::new();
    for line in said.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        match fields[..] {
            ["decl", module, name] => {
                let i = *at.entry(module.to_string()).or_insert_with(|| {
                    listing.modules.push((module.to_string(), vec![]));
                    listing.modules.len() - 1
                });
                listing.modules[i].1.push(name.to_string());
            }
            ["eqn", of, name] => listing.equations.entry(of.to_string()).or_default().push(name.to_string()),
            _ => {}
        }
    }
    Ok(listing)
}

/// Split the declarations into groups whose names fit on one command line.
/// A module too large for one group becomes several parts.
fn batches(listing: &Listing) -> Vec<Vec<(String, Vec<String>)>> {
    let mut groups: Vec<Vec<(String, Vec<String>)>> = vec![vec![]];
    let mut used = 0;
    for (module, names) in &listing.modules {
        let cost = |n: &String| n.len() + 1 + listing.equations.get(n).map_or(0, |v| v.iter().map(|e| e.len() + 1).sum::<usize>());
        let total: usize = names.iter().map(cost).sum();
        if used > 0 && used + total > ARGUMENT_LIMIT {
            groups.push(vec![]);
            used = 0;
        }
        let mut part = 1;
        let mut chunk = vec![];
        for n in names {
            if used + cost(n) > ARGUMENT_LIMIT && !chunk.is_empty() {
                let label = format!("{module}.part{part}");
                groups.last_mut().expect("never empty").push((label, std::mem::take(&mut chunk)));
                groups.push(vec![]);
                part += 1;
                used = 0;
            }
            used += cost(n);
            chunk.push(n.clone());
        }
        let label = if part == 1 { module.clone() } else { format!("{module}.part{part}") };
        groups.last_mut().expect("never empty").push((label, chunk));
    }
    groups.retain(|g| !g.is_empty());
    groups
}

/// Export the listed declarations and translate them as they stream in.
fn export_and_translate(lean: &Lean, modules: &[String], listing: &Listing, r: &Request) -> Result<Vec<PathBuf>, String> {
    let everything: Vec<String> = listing.modules.iter().flat_map(|(_, n)| n.iter().cloned()).collect();
    let mut written = vec![];
    for group in batches(listing) {
        let names: Vec<&String> = group.iter().flat_map(|(_, n)| n).collect();
        let equations: Vec<&String> = names.iter().filter_map(|n| listing.equations.get(*n)).flatten().collect();
        let mut child = Command::new(&lean.export)
            .current_dir(&lean.dir)
            .env("LEAN_PATH", &lean.path)
            .arg("HeddleEquations")
            .args(modules)
            .arg("--")
            .args(&names)
            .args(&equations)
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("cannot run leanexport: {e}"))?;
        let pipe = child.stdout.take().ok_or("no output from leanexport")?;
        let env = Env::load(BufReader::with_capacity(1 << 20, pipe));
        let status = child.wait().map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("leanexport failed".into());
        }
        let documents: Vec<Document> = group
            .iter()
            .map(|(module, names)| {
                let file = |ext: &str| r.out_dir.join(format!("{module}.{ext}"));
                written.push(file("tex"));
                Document { tex: Some(file("tex").to_string_lossy().into_owned()), exact: r.exact.then(|| file("exact.md").to_string_lossy().into_owned()), names: names.clone() }
            })
            .collect();
        translate(env?, &documents, &everything, &r.options)?;
    }
    Ok(written)
}

/// Translate a `.lean` file or a directory; returns the LaTeX files written.
pub fn run(r: &Request) -> Result<Vec<PathBuf>, String> {
    let scratch = Scratch::new()?;
    let (lean, modules) = prepare(r, &scratch.0)?;
    // Modules that declare the same name cannot be imported together; then take them one by one.
    let groups: Vec<Vec<String>> = match gather(&lean, &modules, &scratch.0) {
        Ok(_) => vec![modules.clone()],
        Err(_) if modules.len() > 1 => {
            eprintln!("the modules cannot be imported together; translating them one at a time");
            modules.iter().map(|m| vec![m.clone()]).collect()
        }
        Err(e) => return Err(e),
    };
    std::fs::create_dir_all(&r.out_dir).map_err(|e| format!("{}: {e}", r.out_dir.display()))?;
    let mut written = vec![];
    for group in &groups {
        let mut listing = gather(&lean, group, &scratch.0)?;
        if !r.only.is_empty() {
            for (_, names) in &mut listing.modules {
                names.retain(|n| r.only.contains(n));
            }
            listing.modules.retain(|(_, n)| !n.is_empty());
        }
        if listing.modules.is_empty() {
            continue;
        }
        written.extend(export_and_translate(&lean, group, &listing, r)?);
    }
    if written.is_empty() {
        return Err(if r.only.is_empty() { "no declarations found".into() } else { format!("not found: {}", r.only.join(", ")) });
    }
    Ok(written)
}

/// Typeset with `pdflatex`, twice so that references resolve.
pub fn pdf(tex: &Path) -> Result<(), String> {
    let dir = tex.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let name = tex.file_name().ok_or("bad file name")?;
    for _ in 0..2 {
        let status = Command::new("pdflatex")
            .current_dir(dir)
            .args(["-interaction=nonstopmode", "-halt-on-error"])
            .arg(name)
            .stdout(Stdio::null())
            .status()
            .map_err(|e| format!("cannot run pdflatex: {e}\nInstall a TeX distribution, or compile {} yourself.", tex.display()))?;
        if !status.success() {
            return Err(format!("pdflatex failed on {}; see the .log file beside it", tex.display()));
        }
    }
    for leftover in ["aux", "log", "out"] {
        let _ = std::fs::remove_file(tex.with_extension(leftover));
    }
    Ok(())
}
