# SigmaOS-emerge Component Wiki

Gentoo emerge wrapper for SigmaOS. Delegates to the system's emerge (Portage) while tracking installs in the SigmaOS solver DB. Supports install, remove, and search actions. Honors USE flags via the system's make.conf.

## Overview

SigmaOS-emerge is a SigmaOS component. **Kind:** package_manager · **Category:** sigmaos

**Provides:** `package_manager`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** Stable

**Test evidence:** Wrapper scripts tested on target distro

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** Integration with sigmaos-pm dispatcher

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
