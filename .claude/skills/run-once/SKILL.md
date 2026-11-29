---
name: run-once
description: Build, test, and smoke-drive the once CLI (a Rust tool-version manager). Use for "run once", "build once", "test once", "smoke test once", "drive once".
---

# Run: once

`once` is a Rust CLI that manages tool versions not covered by package
managers (rust via rustup, node via volta, python via uv, plus dotfile
config sync). It is **not** a long-running app — it is a CLI you drive
by invoking subcommands and checking stdout/exit code.

**Agent path:** run the smoke driver — it builds the binary, seeds a
temp management dir with a fake tool, and exercises
`list`/`add`/`env`/`enable`/`hook` end-to-end:

```bash
bash .claude/skills/run-once/smoke.sh
```

Expected tail of output: `SMOKE OK` (exit 0). Anything else is a
failure — read the failing step.

Paths below are relative to the repo root (`<unit>/`, where `Cargo.toml`
lives).

## Prerequisites

Rust toolchain (cargo + rustc). Install via <https://rustup.rs>.

On Windows/MSYS, `cargo` is at `~/.cargo/bin` and often **not on PATH** —
the driver handles that. If `cargo` was migrated into a once-managed
`soft/.cargo` (this repo's own tooling), the driver finds that too and
sets `CARGO_HOME`/`RUSTUP_HOME` accordingly.

## Build

```bash
cargo build
```

Binary lands at `target/debug/once` (Windows: `target/debug/once.exe`).

## Test

Unit tests live in each module (`src/*.rs` under `#[cfg(test)]`):

```bash
cargo test
```

Run one module: `cargo test version::` or a single test with
`cargo test <test_name>`.

## Run (agent path)

```bash
bash .claude/skills/run-once/smoke.sh
```

The driver (`smoke.sh`) does the whole loop: `cargo build --quiet`,
creates a temp `<dir>/mgmt/git/latest/info.toml` (fake tool) + a project
`once.toml` pointing at it, then asserts:

- `once list` shows `git: latest`
- `once add git` writes `"git"` into `once.toml`
- `once env --paths` prints a `git/latest/soft/bin` path
- `once enable` prints `GIT_DEMO=`
- `once hook zsh` prints `chpwd`

The `GIT_DEMO = "$SOFT/config"` `[env]` entry also verifies the `$SOFT`
placeholder and env-var auto-uppercasing.

## Run (human path)

The CLI itself (after `cargo build`):

```bash
./target/debug/once --help
./target/debug/once list
./target/debug/once env
```

`once` reads its config from `~/.once.toml` (global: `dir` + `tools`)
merged with `./once.toml` (project override). To run any command without
touching the real global config, use a temp dir with a project
`once.toml` — exactly what `smoke.sh` does.

## Gotchas

- **`cargo` not on PATH (Windows/MSYS).** `~/.cargo/bin` isn't always in
  the MSYS PATH; the driver prepends it.
- **`bin_dir` is an array**, not a single string:
  `bin_dir = ["bin"]`, not `bin_dir = "bin"`.
- **Config-sync section is `[conf]`**, not `[path]`. Values may be a bare
  target path (link), `{ path = ..., type = "copy" }`, or an array of
  targets (one per platform).
- **`[env]` names are auto-uppercased** on output (`rustup_home` →
  `RUSTUP_HOME`); `$SOFT` expands to the tool's absolute `soft/` dir.
- **`once` uses `dirs::home_dir()`** (Windows `%USERPROFILE%`), not MSYS
  `$HOME`. So `~/.once.toml` resolves to `C:\Users\<u>\.once.toml`, not
  the MSYS home.
- **Tool identity rule:** a directory under the management `dir` is a
  tool iff its name does not start with `.` **and** it contains a
  `latest/` subdirectory.

## Troubleshooting

- `cargo not found` → `export PATH="$HOME/.cargo/bin:$PATH"`, or install
  rustup.
- `工具 X 不存在于管理目录 ...` from `once add` → the tool has no
  `latest/` dir under the management `dir`.
- `once.exe test` / `Found argument 'test'` → that's a cargo test-harness
  artifact; use `cargo test`, not `once test`.
