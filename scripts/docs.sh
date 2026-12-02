#!/usr/bin/env bash
# Builds Kanon's site: runs the shared features through kanon-py and kanon-ts against this
# checkout, joins their run reports with `kanon pages`, and builds the site with the MkDocs
# plugin. Needs Rust, uv, Node and Bun.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
work="$root/target/kanon-packages"
mkdir -p "$work" "$root/.kanon"

for repository in kanon-py kanon-ts; do
  if [ ! -d "$work/$repository/.git" ]; then
    git clone --quiet --depth 1 "https://github.com/mde-pach/$repository" "$work/$repository"
  fi
  # The package runs against this checkout of the core, not its pinned one.
  rm -rf "$work/$repository/core"
  mkdir "$work/$repository/core"
  tar -C "$root" --exclude=./.git --exclude=./.kanon --exclude=./target --exclude=./site --exclude=./node_modules -cf - . \
    | tar -C "$work/$repository/core" -xf -
done

echo "Running the shared features with kanon-py"
cd "$work/kanon-py"
uv venv --quiet --allow-existing --python 3.12 .venv
uv pip install --quiet --python .venv/bin/python maturin --group docs
VIRTUAL_ENV=$PWD/.venv .venv/bin/maturin develop --quiet
.venv/bin/pytest compatibility -q --kanon-report "$root/.kanon/python.json"

echo "Running the shared features with kanon-ts"
cd "$work/kanon-ts"
bun install --silent
(cd packages/core && bun run build:debug >/dev/null && bun run build:ts >/dev/null)
for package in vitest jest vitepress; do (cd packages/$package && bun run build >/dev/null); done
(cd packages/vitest && KANON_REPORT="$root/.kanon/typescript.json" bun run vitest run --config compatibility/vitest.config.ts)

cd "$root"
"$work/kanon-py/.venv/bin/kanon" pages --strip core/ .kanon/python.json .kanon/typescript.json
DISABLE_MKDOCS_2_WARNING=true "$work/kanon-py/.venv/bin/mkdocs" build --strict
