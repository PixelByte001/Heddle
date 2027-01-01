//! Heddle: Lean proofs, written as mathematics.

mod doc;
mod env;
mod exact;
mod json;
mod kernel;
mod latex;
mod project;
mod proof;
mod tex;
mod translate;

use std::io::BufReader;
use std::path::PathBuf;
use translate::{translate, Document, Options};

const USAGE: &str = "\
heddle: translate Lean proofs into mathematics

usage: heddle <INPUT> [options]

INPUT is one of
  File.lean        one file (inside a Lake project or on its own)
  directory        a Lake project, or a folder of .lean files
  export.ndjson    the output of `leanexport` (use - for standard input)

For every module, heddle writes NAME.tex (the paper) and NAME.exact.md
(a lossless listing of the kernel terms, for cross-checking).

options
  -o, --out DIR          output directory (default: heddle-out)
  --only NAME            translate only this declaration (repeatable)
  --statements           statements without proofs
  --expand-automation    spell out the certificates of omega, grind, linarith, ring, …
  --no-exact             do not write the exact listings
  --no-build             do not run `lake build` first
  --pdf                  also run pdflatex
  -h, --help             this text
  -V, --version          the version";

struct Args {
    input: String,
    out: PathBuf,
    only: Vec<String>,
    options: Options,
    exact: bool,
    build: bool,
    pdf: bool,
}

fn args() -> Result<Option<Args>, String> {
    let mut o = Args { input: String::new(), out: "heddle-out".into(), only: vec![], options: Options::default(), exact: true, build: true, pdf: false };
    let mut a = std::env::args().skip(1);
    while let Some(x) = a.next() {
        let mut value = || a.next().ok_or(format!("{x} needs a value"));
        match x.as_str() {
            "-o" | "--out" => o.out = value()?.into(),
            "--only" => o.only.push(value()?),
            "--statements" => o.options.statements = true,
            "--expand-automation" => o.options.expand_automation = true,
            "--no-exact" => o.exact = false,
            "--no-build" => o.build = false,
            "--pdf" => o.pdf = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(None);
            }
            "-V" | "--version" => {
                println!("heddle {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            _ if o.input.is_empty() && (x == "-" || !x.starts_with('-')) => o.input = x,
            _ => return Err(format!("unknown argument {x}\n\n{USAGE}")),
        }
    }
    if o.input.is_empty() {
        return Err(USAGE.into());
    }
    Ok(Some(o))
}

/// Translate a finished export; every theorem, unless `--only` says otherwise.
fn from_export(a: &Args) -> Result<Vec<PathBuf>, String> {
    let (input, stem): (Box<dyn std::io::Read>, String) = if a.input == "-" {
        (Box::new(std::io::stdin()), "export".into())
    } else {
        let p = PathBuf::from(&a.input);
        let stem = p.file_stem().map_or("export".into(), |s| s.to_string_lossy().into_owned());
        (Box::new(std::fs::File::open(&p).map_err(|e| format!("{}: {e}", a.input))?), stem)
    };
    let env = env::Env::load(BufReader::with_capacity(1 << 20, input))?;
    std::fs::create_dir_all(&a.out).map_err(|e| format!("{}: {e}", a.out.display()))?;
    let tex = a.out.join(format!("{stem}.tex"));
    let exact = a.exact.then(|| a.out.join(format!("{stem}.exact.md")).to_string_lossy().into_owned());
    let document = Document { tex: Some(tex.to_string_lossy().into_owned()), exact, names: a.only.clone() };
    translate(env, &[document], &[], &a.options)?;
    Ok(vec![tex])
}

fn run() -> Result<(), String> {
    let Some(a) = args()? else { return Ok(()) };
    let is_export = a.input == "-" || a.input.ends_with(".ndjson");
    let written = if is_export {
        from_export(&a)?
    } else {
        project::run(&project::Request {
            input: a.input.clone().into(),
            out_dir: a.out.clone(),
            exact: a.exact,
            build: a.build,
            only: a.only.clone(),
            options: a.options.clone(),
        })?
    };
    for tex in &written {
        if a.pdf {
            project::pdf(tex)?;
        }
        println!("{}", tex.display());
    }
    Ok(())
}

fn main() {
    // Deeply nested proof terms need a large stack; only the pages actually used cost memory.
    let worker = std::thread::Builder::new().stack_size(1 << 30).spawn(run).expect("cannot start worker thread");
    match worker.join() {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
        Err(_) => std::process::exit(101),
    }
}
