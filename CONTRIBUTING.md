# Contributing to Heddle

## Reporting a wrong translation

A paper that says something different from what Lean checked is the most serious kind of bug.
Please open an issue with:

1. A small `.lean` snippet that shows the problem.
2. What Heddle wrote (the lines from `M.tex`, and the matching lines from `M.exact.md`).
3. What you expected it to say.
4. Your Heddle version (`heddle --version`), Lean version and operating system.

## Changing the code

- Run `cargo test` before opening a pull request. It does not need Lean.
- If you change what the paper says, also run `heddle` on the files in `examples/` with `--pdf`
  and include the before and after text in the pull request.
- Heddle has no dependencies. Please keep it that way unless there is a strong reason.

## Rules for the paper

- It must never say more than the kernel terms do. When a readable phrasing and an accurate
  one conflict, choose the accurate one.
- Nothing is truncated or silently dropped.
- The exact listing stays a direct transcription of the terms.

Contributions are accepted under the Apache 2.0 license.
