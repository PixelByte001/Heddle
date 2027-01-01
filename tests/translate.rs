//! Translates a committed export, so these tests run without Lean.
//! The fixture comes from `examples/Basics.lean`; each test guards one way a translation
//! could state something false or leave something out.

use std::process::Command;
use std::sync::OnceLock;

struct Output {
    tex: String,
    exact: String,
}

fn translated() -> &'static Output {
    static OUTPUT: OnceLock<Output> = OnceLock::new();
    OUTPUT.get_or_init(|| {
        let root = env!("CARGO_MANIFEST_DIR");
        let dir = std::env::temp_dir().join(format!("heddle-test-{}", std::process::id()));
        let names = [
            "fin_wraps", "Tree", "Tree.mirror", "and_swap", "secret", "_private.Basics.0.hidden", "uses_hidden", "half", "sub_truncates",
            "Tree.mirror_mirror", "Pt", "Point", "origin", "uses_sorry",
        ];
        let mut c = Command::new(env!("CARGO_BIN_EXE_heddle"));
        c.arg(format!("{root}/tests/fixtures/basics.ndjson")).arg("-o").arg(&dir);
        for n in names {
            c.args(["--only", n]);
        }
        let status = c.status().expect("heddle runs");
        assert!(status.success());
        let read = |f: &str| std::fs::read_to_string(dir.join(f)).expect("output written");
        let out = Output { tex: read("basics.tex"), exact: read("basics.exact.md") };
        let _ = std::fs::remove_dir_all(&dir);
        out
    })
}

fn block<'a>(tex: &'a str, lean_name: &str) -> &'a str {
    let tag = format!(r"[\leanname{{{lean_name}}}]");
    let start = tex.find(&tag).unwrap_or_else(|| panic!("{lean_name} missing"));
    let rest = &tex[start + tag.len()..];
    &rest[..rest.find(r"[\leanname{").unwrap_or(rest.len())]
}

#[test]
fn natural_subtraction_is_not_ordinary_subtraction() {
    assert!(block(&translated().tex, r"sub\_truncates").contains(r"\dotminus"));
}

#[test]
fn modular_arithmetic_is_marked() {
    assert!(block(&translated().tex, r"fin\_wraps").contains(r"\mathrm{mod}\,3"));
}

#[test]
fn opaque_constants_have_no_stated_value() {
    let b = block(&translated().tex, "secret");
    assert!(b.contains("opaque"));
    assert!(!b.contains("default"));
}

#[test]
fn sorry_is_announced() {
    assert!(block(&translated().tex, r"uses\_sorry").contains("NOT PROVED"));
}

#[test]
fn axioms_are_stated_as_axioms() {
    assert!(translated().tex.contains(r"We postulate an element $\operatorname{Point}$"));
}

#[test]
fn private_theorems_are_cited() {
    assert!(block(&translated().tex, r"uses\_hidden").contains(r"Theorem~\ref"));
}

#[test]
fn induction_names_its_hypotheses() {
    let b = block(&translated().tex, r"Tree.\allowbreak{}mirror\_mirror");
    assert!(b.contains("by induction on") && b.contains("Induction hypothesis"));
}

#[test]
fn the_exact_listing_has_every_declaration() {
    let e = &translated().exact;
    for name in ["fin_wraps", "secret", "uses_sorry", "Tree.mirror_mirror"] {
        assert!(e.contains(&format!("## Declaration `{name}`")), "{name}");
    }
    assert!(e.contains("depends on `sorry`"));
}
