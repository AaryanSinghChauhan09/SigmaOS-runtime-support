# SigmaOS-runtime-support — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-runtime-support` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Shared runtime primitives extracted from SigmaOS-system: config, error, crypto entropy, klib shims, service, orchestrator
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-runtime-support` · Version `0.1.0` · Kind `common_lib` · Category `System Services`
- **Declared Maturity:** `Unspecified` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** 1 dedicated test file(s) under tests/
- **Next Milestone:** Tracked under `## What's next` below
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 9 source file(s), 412 non-empty LOC, 1 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `anyhow`, `log`, `serde`, `thiserror`, `toml`
- **CI Workflows:** `ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-runtime-support.git` · Last Commit: `7b7aac5 (2026-12-08) chore: forbid unsafe_code at crate roots` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** runtime-config, component-error, crypto-entropy, klib, service-lifecycle, orchestrator
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present (WARNING: contains unreplaced `$comp` placeholder)
- **Reverse Dependents (2):** `SigmaOS-cleaner`, `SigmaOS-user-manager`
- **Declared Dependencies (4, 4 unresolved):**
- `serde` -> **UNRESOLVED** (no matching sibling repo `sigmaos-serde` found in `sigmaos-work/`)
- `thiserror` -> **UNRESOLVED** (no matching sibling repo `sigmaos-thiserror` found in `sigmaos-work/`)
- `anyhow` -> **UNRESOLVED** (no matching sibling repo `sigmaos-anyhow` found in `sigmaos-work/`)
- `log` -> **UNRESOLVED** (no matching sibling repo `sigmaos-log` found in `sigmaos-work/`)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Init System, Service Supervision & Daemons)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** systemd (unit dependency graph, socket activation, sd_notify); s6 & runit (minimal, race-free process supervision); OpenRC (declarative service dependencies & runlevels).

- Model service startup as a DAG with cycle detection, explicit readiness signaling, and bounded restart backoff.
- Separate mechanism (process spawning, cgroups, signal handling) from policy (unit definitions, runlevel profiles).
- Handle `SIGTERM`/`SIGHUP` cleanly with deterministic shutdown timeouts and no zombie child processes.
- Test dependency ordering, crash-restart throttling, and timeout escalation in isolated unit tests.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Resolve or implement the 4 unresolved `depends_on` sibling reference(s) and verify via `./tools-sigmaos.sh check`.
- [ ] Replace `$comp` template placeholders in `wiki/` and sync to the SigmaOS GitHub Wiki.

### 4.2 Architecture & Feature Roadmap (Init System, Service Supervision & Daemons)

1. Implement DAG-based service dependency resolution, socket activation, and readiness notification (`sd_notify`/s6 pattern).
2. Enforce per-service cgroups v2 resource limits, capability bounding sets, and structured journal logging.
3. Add deterministic chaos/restart-backoff integration tests for crash loops and graceful shutdown timeouts.

### 4.3 Debian-Track Readiness (Debian/Mint-style stability)

This shared runtime library underpins both tracks:

1. **Debian consumption path** — Debian-track components (`SigmaOS-system`, `SigmaOS-apt`, `SigmaOS-dpkg`, …) link these primitives; keep the public surface stable so `trixie-sigmaos` `.deb` builds against it do not churn.
2. **Signed publish** — Rust library crates ship inside component `.deb`s via `SigmaOS-pkgs-deb`; suite ingestion requires the maintainer signing key (`SIGMAOS_DEB_SIGN_KEY` from CI secrets, never committed).
3. **Parity upkeep** — config/error/entropy semantics must behave identically on Arch and Debian trixie userlands; add cross-track smoke coverage when primitives change.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Stable`
- **Test evidence:** GitHub Actions CI workflow present (.github/workflows)
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
