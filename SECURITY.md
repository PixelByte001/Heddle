# Security

## Translating runs code

`heddle` builds the Lean files and projects you give it. Lean elaboration and Lake build
scripts can run arbitrary programs, so treat translating a project like building it:
only do it with code you trust, or in a disposable machine such as a CI runner.

## Reporting a vulnerability

Please do not open a public issue. Use **Report a vulnerability** on the repository's
Security tab, and include the steps to reproduce it.
