# Flagship parity (Batch C, 2026-12-31) — taiwan-qc-platform

Creator: HHHuang. License: MIT.

- Theme: Primer tokens + Linear type/radius/shadow, day/night toggle
  (additive CSS/JS only; original layout and operations unchanged).
- Six-language UI: partial translation (AI card + main copy), labelled.
- Local AI: `GET /api/ai/status`, `POST /api/ai/start|stop` — gate only,
  shared Ollama untouched; load/temperature downshift (>=85C smaller
  model, >=90C inference deferred, no cloud escalation); unreadable
  load/temperature is `cannot_judge`, never idle/safe.
- Evidence: `GET /api/evidence`; 本套非 GIS 圖磚服務，PMTiles 不適用，明示 cannot_judge，不假造
- Offline: local service starts offline; CDN/tiles/upstream realtime
  data need connectivity; stale/missing offline data is not a safety
  conclusion. No service worker unless stated elsewhere in this repo.
- Screenshot: docs/screenshot.png retaken this batch (headless Chromium,
  local service); screen confirmation by Frank still pending.
- Verification: cargo check/build + service restart + curl (see batch
  report); cargo audit (RustSec) run this batch. Not committed/pushed
  pending Frank confirmation.

- Flagship v1.1.0 upgrade (2026-12-31, pending Frank confirmation, not
  committed/pushed): existing taiwan-qc-platform (8912 socket) upgraded in
  place instead of a duplicate project; isolated verification on port
  8941. Added /api/roles, /api/readiness (document completeness, deadline
  risk, missing-tier cannot_judge, SHA-256 fingerprint, statistics),
  dashboard readiness card; screenshot retaken from the live local UI.
  Creator HHHuang, MIT, no personal data collected, 127.0.0.1 only.
