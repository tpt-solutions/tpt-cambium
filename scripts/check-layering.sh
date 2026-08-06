#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Enforces the architectural layering rule: domain "organ" crates may depend
# ONLY on tpt-cambium-core, never on a sibling domain crate. Run in CI.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
domains=(grid well garden forge clinic patch)
bad=0

for d in "${domains[@]}"; do
  crate="tpt-cambium-$d"
  toml="$root/crates/domains/$crate/Cargo.toml"
  # Collect every tpt-cambium-* dependency name referenced in the manifest.
  deps="$(grep -oE 'tpt-cambium-[a-z]+' "$toml" | sort -u || true)"
  for dep in $deps; do
    if [ "$dep" = "$crate" ]; then
      continue
    fi
    if [ "$dep" != "tpt-cambium-core" ]; then
      echo "LAYERING VIOLATION: $crate depends on $dep (domains may only depend on tpt-cambium-core)"
      bad=1
    fi
  done
done

if [ "$bad" -eq 0 ]; then
  echo "layering OK: all domain crates depend only on tpt-cambium-core"
fi
exit "$bad"
