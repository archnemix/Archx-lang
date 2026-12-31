<!-- How to report a security vulnerability in Archx or in programs it compiles. -->

# Security Policy

## Reporting a vulnerability

Please report suspected vulnerabilities privately to the maintainers via GitHub's
**private vulnerability reporting** (repository → Security → Advisories → *Report a
vulnerability*) instead of opening a public issue. Include: affected version/commit,
a minimal Archx program that triggers the issue, observed vs. expected behaviour, and
the platform (OS/arch, clang version).

Relevant classes for a compiler like Archx include: memory unsafety in generated code
(UB, poison-propagating `nsw`/`nuw` without proof), sanitizer/escape-analysis escapes,
FFI boundary unsoundness, and toolchain-driver command injection.

## Supported versions

Only the latest tagged release on the default development branch receives fixes.
Pre-release/version-mismatched states (see `docs/IMPLEMENTATION_STATUS.md` §1) are not
supported — use a tagged release build.

## Hardening guarantees (what's already enforced)

Generated code is built to be safe by construction: trapping checked arithmetic,
proof-carrying IR (`tools/audit_proofs.py`), ASan+LSan and `--wrap=malloc` leak gates,
the AX-098 sanitizer matrix, and hardened release profiles (AX-097). Documented
opt-outs (`@archx.unsafe("proof")` + safety decorators) void those guarantees for the
annotated function only — see `docs/SPEC.md` §20.
