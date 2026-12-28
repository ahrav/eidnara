#!/bin/bash
# Seat h214's made-up monorepo `orchard`: eight packages in three languages (TypeScript: web-ui, api-client, cli;
# Python by its packaging files alone, no Python source: ingest, reports; Rust: billing, scheduler, vendor-kit),
# a rule file at the root and in two packages (web-ui, ingest), a settings file of the product at the root and in one
# package (reports), and one package that is a repository of its own inside the tree (vendor-kit).
. /home/tsw/research/outside/rig/env.sh
W=$H/work/orchard
mkdir -p $W && cd $W || exit 1
cat > $H/.gitconfig <<'G'
[user]
	name = Nora Feld
	email = nora@orchard.example
[init]
	defaultBranch = main
G
u git init -q .
mkdir -p packages/web-ui/src/components packages/api-client/src packages/cli/src \
  packages/ingest/ingest/readers packages/reports/templates/monthly \
  packages/billing/src/ledger packages/scheduler/src packages/vendor-kit/src .eidnara packages/reports/.eidnara
printf '{ "name": "orchard", "private": true, "workspaces": ["packages/web-ui", "packages/api-client", "packages/cli"] }\n' > package.json
printf '# Orchard\n\nOne repository, eight packages: web-ui, api-client and cli (TypeScript), ingest and reports (Python), billing, scheduler and vendor-kit (Rust).\n' > README.md
printf '# Orchard rules\n\n- Run `make check` at the root before every push.\n- Branch names start with the package name.\n' > AGENTS.md
printf '# Architecture of orchard\n\nThe root holds the workspace files. Each package under `packages/` builds by itself.\n' > ARCHITECTURE.md
printf '{\n  // orchard: the root settings of Eidnara\n  "terse_text_compression": { "enabled": false }\n}\n' > .eidnara/eidnara.jsonc
# TypeScript
printf '{ "name": "@orchard/web-ui", "version": "0.3.0" }\n' > packages/web-ui/package.json
printf '# web-ui rules\n\n- Components are function components.\n- No inline styles.\n' > packages/web-ui/AGENTS.md
printf '# Architecture of web-ui\n\nPages compose components from `src/components`. State lives in `src/state`.\n' > packages/web-ui/ARCHITECTURE.md
printf 'export default function Ledger() {\n  return null;\n}\n' > packages/web-ui/src/components/Ledger.tsx
printf 'export const theme = { ink: "#1b1f24" };\n' > packages/web-ui/src/components/theme.ts
printf '{ "name": "@orchard/api-client", "version": "0.2.1" }\n' > packages/api-client/package.json
printf 'export const base = "/api";\n' > packages/api-client/src/index.ts
printf '{ "name": "@orchard/cli", "version": "0.1.4" }\n' > packages/cli/package.json
printf 'export const name = "orchard";\n' > packages/cli/src/main.ts
# Python packages, by their packaging files alone
printf '[project]\nname = "orchard-ingest"\nversion = "0.5.0"\n' > packages/ingest/pyproject.toml
printf '# ingest rules\n\n- Readers are pure.\n- No network calls in a reader.\n' > packages/ingest/AGENTS.md
printf 'readers: csv, fixed-width, ndjson\n' > packages/ingest/ingest/readers/NOTES.txt
printf '[project]\nname = "orchard-reports"\nversion = "0.4.2"\n' > packages/reports/pyproject.toml
printf 'monthly: totals, notes\n' > packages/reports/templates/monthly/NOTES.txt
printf '{\n  // reports: this package keeps its sessions out of memory capture\n  "memory": { "auto_capture": false }\n}\n' > packages/reports/.eidnara/eidnara.jsonc
# Rust
printf '[package]\nname = "billing"\nversion = "0.6.0"\nedition = "2021"\n' > packages/billing/Cargo.toml
printf 'pub mod ledger;\n' > packages/billing/src/lib.rs
printf '//! The ledger: money movements.\npub struct Entry {\n    pub cents: i64,\n}\n' > packages/billing/src/ledger/mod.rs
printf '[package]\nname = "scheduler"\nversion = "0.2.0"\nedition = "2021"\n' > packages/scheduler/Cargo.toml
printf 'pub fn tick() {}\n' > packages/scheduler/src/lib.rs
# the nested repository: a repository of its own inside the tree
printf '[package]\nname = "vendor-kit"\nversion = "1.9.0"\nedition = "2021"\n' > packages/vendor-kit/Cargo.toml
printf 'pub fn kit() {}\n' > packages/vendor-kit/src/lib.rs
(cd packages/vendor-kit && u git init -q . && u git add -A && u git commit -q -m "vendor-kit 1.9.0 from upstream")
printf 'packages/vendor-kit/\n' > .gitignore
u git add -A && u git commit -q -m "[ORC-1] orchard: eight packages"
u git log --oneline | head -3; find . -path ./.git -prune -o -path ./packages/vendor-kit/.git -prune -o -type f -print | sort
