#!/usr/bin/env bash
# NFR-006 (filament-core-service) verification: per-artifact CLI extract
# p95 ≤ 50 ms. Requires `hyperfine` in PATH; uses the Quire CLI pinned in
# tools/ (`make modules`), or `$QUIRE` when set.
#
# Render was removed (FR-002 CR, 2026-06-04): the per-archetype templates are
# the authoring source of truth and quire-rs enforces structure with no render
# step. The hot path is now `quire extract <doc.md> --module …`, so the bench
# exercises that against a filled template.
#
# Usage: scripts/bench_quire_cli.sh   (or `make bench`)
#
# Reports mean + stddev per archetype via hyperfine; CI gate stays
# enforced upstream in quire-cli's bench lane, not here.

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
MODULE="$ROOT/spec_artifacts_iso"
QUIRE="${QUIRE:-$ROOT/tools/node_modules/.bin/quire}"

if [[ ! -x "$QUIRE" ]]; then
  echo "$QUIRE not found — run 'make modules' (or set QUIRE)." >&2
  exit 1
fi

if ! command -v hyperfine >/dev/null; then
  echo "hyperfine not on PATH — install via 'cargo install hyperfine'" >&2
  exit 1
fi

# The FR template is a filled, conformant authoring document. extract reads
# its archetype from frontmatter and yields structured records + edges.
DOC_FR="$MODULE/templates/fr.md"

if [[ ! -f "$DOC_FR" ]]; then
  echo "FR template not found at $DOC_FR" >&2
  exit 1
fi

# One bench run per archetype the original harness covered (fr). Extend
# by adding more archetype/document pairs below.
hyperfine -N --warmup 5 --runs 100 \
  --command-name "quire extract FR" \
  "$QUIRE extract $DOC_FR --module $MODULE"
