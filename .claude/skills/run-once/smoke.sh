#!/usr/bin/env bash
# Smoke-test the once CLI on a clean checkout: build, seed a temp
# management dir, and drive the core commands (list/add/env/enable/hook).
# Exits non-zero if any command's output is wrong.
set -euo pipefail

# Repo root is three levels up from this script (.claude/skills/run-once/).
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

# Locate cargo: on PATH, at the rustup default, or (on this box) migrated
# into the once-managed rust tool. The last case needs CARGO_HOME/RUSTUP_HOME.
if command -v cargo >/dev/null 2>&1; then
  :
elif [ -x "$HOME/.cargo/bin/cargo" ] || [ -x "$HOME/.cargo/bin/cargo.exe" ]; then
  export PATH="$HOME/.cargo/bin:$PATH"
elif [ -x "$HOME/dotfiles/rust/latest/soft/.cargo/bin/cargo.exe" ]; then
  export PATH="$HOME/dotfiles/rust/latest/soft/.cargo/bin:$PATH"
  export CARGO_HOME="$HOME/dotfiles/rust/latest/soft/.cargo"
  export RUSTUP_HOME="$HOME/dotfiles/rust/latest/soft/.rustup"
else
  echo "cargo not found; install Rust first (https://rustup.rs)" >&2
  exit 1
fi

cargo build --quiet
ONCE="$ROOT/target/debug/once"
[ -f "$ONCE.exe" ] && ONCE="$ONCE.exe"

# Temp scenario: a fake "git" tool under a temp management dir, plus a
# project once.toml pointing at it (no need to touch ~/.once.toml).
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
WIN_T="$T"
command -v cygpath >/dev/null 2>&1 && WIN_T=$(cygpath -m "$T")

mkdir -p "$T/mgmt/git/latest"
printf 'dependence = []\nbin_dir = ["bin"]\n\n[env]\nGIT_DEMO = "$SOFT/config"\n' \
  > "$T/mgmt/git/latest/info.toml"
printf 'dir = "%s/mgmt"\ntools = []\n' "$WIN_T" > "$T/once.toml"

cd "$T"

echo "== list (fake git tool present) =="
"$ONCE" list | grep -q 'git: latest' && echo "  ok"

echo "== add git =="
"$ONCE" add git
grep -q '"git"' once.toml && echo "  ok"

echo "== env --paths =="
"$ONCE" env --paths | grep -q 'git/latest/soft/bin' && echo "  ok"

echo "== enable (PATH + GIT_DEMO) =="
"$ONCE" enable | grep -q 'GIT_DEMO=' && echo "  ok"

echo "== enable --shell pwsh (Windows 路径，不转 MSYS) =="
"$ONCE" enable --shell pwsh | grep -qF '$env:GIT_DEMO' \
  && "$ONCE" enable --shell pwsh | grep -qF "$WIN_T/mgmt/git/latest/soft/bin" \
  && echo "  ok"

echo "== hook zsh =="
"$ONCE" hook zsh | grep -q 'chpwd' && echo "  ok"

echo "SMOKE OK"
