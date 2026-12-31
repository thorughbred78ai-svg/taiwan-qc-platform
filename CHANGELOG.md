# Changelog

All notable changes to taiwan-qc-platform are documented here.
Format: Keep a Changelog; versioning: SemVer.

## [Unreleased]
- Flagship v1.1.0 (pending Frank confirmation, not committed/pushed): audit
  readiness (`GET/POST /api/readiness`) — document-register completeness,
  defect deadline risk (overdue / due in 7 days / no due date =
  cannot_judge), missing-tier cannot_judge, fail-without-defect and
  hold-point findings, closure statistics, SHA-256 record fingerprint
  (change detection only; authenticity cannot_judge without trusted
  timestamp/signature); three-tier roles (`GET /api/roles`); dashboard
  readiness card. Readiness score is a platform indicator, not an
  official audit score; empty records score cannot_judge, never 0/100.
- hh-spec-v2 unified-spec migration (docs/CI/checker; no behaviour change).

## Unreleased
- hh-vpn-v1: VPN/private-network access rules in hh-spec-v5 (WireGuard mesh/Tailscale, tailnet ACL least privilege, no public exposure, VPN != authorization). 2026-12-31.
- hh-spec-v5 (hh-pii-v1): personal-data protection checklist, `scripts/check_pii.py` DLP scanner, checker `pii:*` + verify pii-scan gate; zero-trust API / rate-limit / cumulative-anomaly guidance. 2026-12-31 fleet revamp.

- Six-language UI fix (hh-i18n-v2): unified zh-TW/en/ja/ko/fr/de switcher translating visible UI text; untranslated proper nouns/upstream data may remain original or English, cannot_judge never means safe.
- hh-spec-v3: verification gate script, AI default qwen3.5:0.8b think:false, low-cost analysis/visual rules.
