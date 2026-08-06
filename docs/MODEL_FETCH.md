# Model-weight & Archive fetch strategy

TPT Cambium must stay **offline by default** and **own its stack**. That means
large binary assets — GGUF model weights and the curated Archive knowledge base
— are deliberately kept **out of git**. They are fetched and verified
out-of-band using a **content-addressed** scheme, so a node can reproduce its
brain deterministically without trusting a mutable URL.

## Why content-addressed

- Git is not a binary store; committing multi-GB weights bloats clones and
  breaks the "copy it everywhere" goal.
- Content addressing (hash of bytes) gives integrity and reproducibility:
  the same hash always means the same weights, and a tampered download fails
  verification.

## What is excluded

| Path | Contents | In git? |
|------|----------|---------|
| `models/` | GGUF weights (1B–3B quantized) | No (see `.gitignore`) |
| `archive/content/` | Archived knowledge blobs | No (see `.gitignore`) |

## Manifest format

A small, human-readable manifest lists each artifact by its content hash and
size. Example (`models/MANIFEST.toml`):

```toml
[[artifact]]
name = "oracle-phi-2-q4_k_m"
sha256 = "b1946ac92492d2347c6235b4d2611184"
size = 1_900_000_000
source = "https://example.infra/models/oracle-phi-2-q4_k_m.gguf"
role = "llm"
```

`archive/MANIFEST.toml` uses the same shape for knowledge blobs (role = "kb").

## Fetch script

`scripts/fetch-models.ps1` (invoked via `just fetch-models`):

1. Reads each `MANIFEST.toml`.
2. Skips artifacts already present and hash-verified in the local dir.
3. Downloads missing artifacts over HTTPS (best-effort; a node can also copy
   them in over LAN/USB — no internet required at runtime).
4. Verifies `sha256` against the manifest; aborts on mismatch.
5. Writes a `.verified` sidecar so re-runs are instant.

## Runtime use

At boot, `tpt-cambium` (the daemon) locates weights under `models/` and the
Archive under `archive/`. If an artifact is missing, ORACLE degrades gracefully
— the node still runs; it just loses that specific capability until the asset
is supplied. **Nothing in the runtime path requires the internet.**

## Licensing of weights

Model weights carry their own licenses (often non-commercial). They are never
part of the MIT/Apache-2.0 source tree; the manifest documents each weight's
license so a node operator can comply.
