<p align="center">
  <img src="assets/heddle.svg" alt="Heddle" width="240">
</p>

<h1 align="center">Heddle</h1>

Heddle translates Lean 4 proofs into mathematics. It reads the terms that Lean's kernel
checked (not your tactic scripts) and writes them as a paper in LaTeX, together with an
exact listing that can be checked against it line by line.

```lean
theorem Tree.mirror_mirror (t : Tree) : t.mirror.mirror = t := by
  induction t with
  | leaf => rfl
  | node l v r ihl ihr => simp [Tree.mirror, ihl, ihr]
```

becomes, in the paper, a theorem with a proof "by induction on t", a base case, an inductive
step with its two induction hypotheses, and a chain of rewritings naming what justifies each.

## Samples

Read what Heddle produces without installing anything:

| Lean source | Paper | Exact listing |
| --- | --- | --- |
| [Basics.lean](examples/Basics.lean) | [PDF](samples/Basics/Basics.pdf) · [LaTeX](samples/Basics/Basics.tex) | [Basics.exact.md](samples/Basics/Basics.exact.md) |
| [Features.lean](examples/Features.lean) | [PDF](samples/Features/Features.pdf) · [LaTeX](samples/Features/Features.tex) | [Features.exact.md](samples/Features/Features.exact.md) |
| [Structures.lean](examples/Structures.lean) | [PDF](samples/Structures/Structures.pdf) · [LaTeX](samples/Structures/Structures.tex) | [Structures.exact.md](samples/Structures/Structures.exact.md) |

## Requirements

- **Lean 4.35.0 or newer**, installed with [elan](https://lean-lang.org/install/).
  Heddle uses the `leanexport` program that ships with these versions.
- **pdflatex**, only if you want PDFs.

## Install

Download the archive for your system from the [latest release](../../releases/latest),
unpack it, and put `heddle` (`heddle.exe` on Windows) in a folder on your `PATH`.

| System | Archive |
| --- | --- |
| Windows | `heddle-windows-x86_64.zip` |
| Linux | `heddle-linux-x86_64.tar.gz`, `heddle-linux-arm64.tar.gz` |
| macOS | `heddle-macos-arm64.tar.gz` (Apple silicon), `heddle-macos-x86_64.tar.gz` (Intel) |

The binaries are not code-signed. Windows may show a SmartScreen warning ("More info",
then "Run anyway"). On macOS, run `xattr -d com.apple.quarantine heddle` once.

To build from source instead, install [Rust](https://rustup.rs) and run
`cargo install --path .`. Heddle has no other dependencies.

## Use

```sh
heddle MyFile.lean              # one file, in a Lake project or on its own
heddle path/to/project          # a whole Lake project (runs `lake build` first)
heddle path/to/folder           # a folder of .lean files without a lakefile
heddle export.ndjson            # the output of leanexport: all theorems in it
heddle MyFile.lean --pdf        # also typeset
heddle examples/Basics.lean     # try it
```

For each module `M` you get, in `heddle-out/`:

| File | Contents |
| --- | --- |
| `M.tex` | The paper: your definitions and theorems, with proofs, then the library results they use |
| `M.exact.md` | Every node of every kernel term as one numbered sentence |

Options: `-o DIR`, `--only NAME`, `--statements`, `--expand-automation`, `--no-exact`,
`--no-build`, `--pdf`. See `heddle --help`.

For a Mathlib project run `lake exe cache get` first, so that Mathlib is not compiled
from source.

### Without installing anything

Fork the repository, add your Lean code, and run the **Translate** workflow from the
Actions tab.

## What is covered

Theorems, lemmas, definitions, pattern matching, structural, well-founded and mutual
recursion, inductive types and predicates (mutual, nested, indexed), coinductive and
inductive fixed points, structures and classes, instances, quotients, axioms, `opaque`
and `partial`, universes, `sorry`, `native_decide`, and private or oddly named declarations.
Every term the kernel knows is handled by the exact listing; the paper renders all of them,
falling back to plain function notation where mathematics has no special symbol.

## How to read the paper

The paper follows Lean's meaning, which sometimes differs from the habits of notation:

- Subtraction on ℕ stops at 0 and is written with a dot. Division by zero is 0.
- Arithmetic in `Fin n`, `UInt32`, `Float` and similar types is marked, because it wraps
  around or rounds.
- A symbol whose meaning you redefined with your own instance is tagged `[using …]`.
- Arguments that Lean infers, and arguments that are proofs, are not written.
  Transport along equalities and the inclusion of a subtype are not written.
- Proofs found by `omega`, `grind`, `linarith`, `ring`, `norm_num` and the like are
  summarised ("by linear integer arithmetic"). `--expand-automation` spells them out.
- Library results are cited and stated in an appendix, not re-proved.
- A long expression gets a name `E₁`, `E₂`, …, defined where it is used. Nothing is cut.
- Axioms beyond the three standard ones, and any use of `sorry`, are announced at each
  result that depends on them.

## How far to trust it

Lean has checked the proofs. **Lean has not checked the translation.** The paper is produced
mechanically from the checked terms, but a bug in Heddle could still misstate something.
The exact listing is the reference: it is a direct transcription of the terms, without any
of the choices above. If the two disagree, the listing is right and we want a bug report
with the Lean source.

Known limits:

- Characters outside the built-in symbol table appear as their code point, e.g. `[U+6F22]`.
  The exact listing keeps them.
- Machine-generated proofs can read mechanically, and very long formulas can overrun the margin.
- Heddle describes the logic. The run-time behaviour of `partial`, `unsafe`,
  `implemented_by` and `extern` code is not part of it.

## Security

Translating a Lean file or project builds it, and building Lean code can run programs on your
machine. Only translate code you trust, or run the **Translate** workflow in a fork.
See [SECURITY.md](SECURITY.md).

## Contributing

Bug reports about wrong or unclear translations are the most useful contribution.
See [CONTRIBUTING.md](CONTRIBUTING.md).

## Development

```sh
cargo test          # needs no Lean: uses tests/fixtures/basics.ndjson
```

| Path | Role |
| --- | --- |
| `tools/Gather.lean` | Lists what you wrote and records its defining equations |
| `src/project.rs` | Builds your code and runs `leanexport` |
| `src/env.rs`, `src/kernel.rs` | Loads the export; type inference and reduction |
| `src/proof.rs` | Proofs as prose |
| `src/tex.rs` | Terms as formulas |
| `src/doc.rs` | Theorems, definitions, appendix |
| `src/exact.rs` | The exact listing |

To publish a release, set the version in `Cargo.toml`, then run the **Release** workflow
from the Actions tab.

## License

[Apache 2.0](LICENSE). See [NOTICE](NOTICE).
