# Changelog

## Unreleased

- A sum, product or count over all elements of a type names the type instead of writing "univ".
- Instance arguments that are propositions, such as `NeZero q`, are stated as assumptions,
  not as cases of the definition or as factors of its type.
- `NeZero n` is written "n ≠ 0".

## 1.0.0

First release.

- `heddle` translates a `.lean` file, a folder, a Lake project or a `leanexport` file.
- For every module: a LaTeX paper and a lossless listing of the kernel terms.
- Definitions are stated through Lean's own defining equations.
- Nothing is truncated: long expressions are given names.
- Logo, contributing guide, security policy and issue templates.
- Binaries for Windows, Linux and macOS, and sample papers.
