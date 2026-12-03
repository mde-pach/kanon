#!/usr/bin/env bash
# Runs kanon-py's and kanon-ts's own scenarios against this checkout of the core, then Kanon's
# checks on the core. Needs Rust, uv, Node and Bun.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
work="$root/target/kanon-packages"
mkdir -p "$work"

for repository in kanon-py kanon-ts; do
  if [ ! -d "$work/$repository/.git" ]; then
    git clone --quiet --depth 1 "https://github.com/mde-pach/$repository" "$work/$repository"
  else
    # A disposable checkout: bring it to the package's latest commit.
    git -C "$work/$repository" fetch --quiet --depth 1 origin main
    git -C "$work/$repository" reset --quiet --hard FETCH_HEAD
  fi
  # The package runs against this checkout of the core, not its pinned one.
  rm -rf "$work/$repository/core"
  mkdir "$work/$repository/core"
  tar -C "$root" --exclude=./.git --exclude=./.kanon --exclude=./target --exclude=./.vitepress --exclude=./node_modules -cf - . \
    | tar -C "$work/$repository/core" -xf -
done

echo "kanon-py's scenarios"
cd "$work/kanon-py"
uv venv --quiet --allow-existing --python 3.12 .venv
uv pip install --quiet --python .venv/bin/python maturin
# With the mkdocs extra: the MkDocs plugin's scenarios build a documentation site.
VIRTUAL_ENV=$PWD/.venv .venv/bin/maturin develop --quiet --extras mkdocs
.venv/bin/pytest -q

echo "kanon-ts's scenarios"
cd "$work/kanon-ts"
bun install --silent
(cd packages/core && bun run build:debug >/dev/null && bun run build:ts >/dev/null)
for package in vitest jest vitepress; do (cd packages/$package && bun run build >/dev/null); done
bun run vitest run

echo "Kanon's checks on the core"
cd "$root"
"$work/kanon-py/.venv/bin/kanon" check
