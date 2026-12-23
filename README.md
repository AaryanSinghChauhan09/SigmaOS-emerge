# SigmaOS emerge Wrapper

> Part of [SigmaOS](https://github.com/AaryanSinghChauhan09) — a modular, rolling-release operating system.

## Overview

SigmaOS-compatible wrapper for the Gentoo emerge package manager. Delegates to the system's emerge while tracking installations in the SigmaOS solver database.

## Usage

```bash
# Install a package
sigmaos-emerge install <package>

# Remove a package
sigmaos-emerge remove <package>

# Search for a package
sigmaos-emerge search <query>

# Update system
sigmaos-emerge update

# Show package info
sigmaos-emerge info <package>

# List installed packages
sigmaos-emerge list [query]

# Check system consistency
sigmaos-emerge check [package]

# List package files
sigmaos-emerge files <package>

# Prune unused dependencies
sigmaos-emerge depclean

# Sync portage tree
sigmaos-emerge sync
```

## Component Metadata

- `kind`: package_manager
- `format`: source
- `tier`: 1
- `stability`: active

## What's next

- Declared next milestone: Integration with sigmaos-pm dispatcher
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — Main ISO build and installer
- [SigmaOS-system-profile](https://github.com/AaryanSinghChauhan09/SigmaOS-system-profile) — Declarative system configuration
- [SigmaOS-pkg-solver](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-solver) — Package solver
