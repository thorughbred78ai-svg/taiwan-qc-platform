# Changelog

All notable changes to taiwan-qc-platform are documented here.
Format: Keep a Changelog; versioning: SemVer.

## [Unreleased]
- PCCES public-template validation v1.4.0 (pending Frank confirmation,
  not committed/pushed): validated against the four official PCC budget
  templates (architectural/road/water-conservation/water, ETenderSheet
  XML up to ~4.0 MB / 944 leaf pay items; see docs/PCCES-DEMO-CASE.md).
  Parser now stack-scans nested PayItems and keeps leaf items only
  (excludes mainItem/subtotal, reads itemNo/refItemCode); caps raised to
  6M chars / 16 MiB body (localhost only); new 02 sitework class plus
  15/16 code fallback and masonry/quality-test/temporary keywords.
  Official template files are not redistributed (licence unstated);
  quantities/prices in templates are zero, so lot estimates remain
  cannot_judge; formal standards still cannot_judge pending contract
  specification version.
- PCCES spec chapter tabling batches 1-3 v1.3.0 (pending Frank
  confirmation, not committed/pushed): 42 outline-specification chapters
  (batch1 03/31/32/33, batch2 05/07/08/09, batch3 22/23/26/34) with
  material/construction checks, test methods, frequency basis and hold
  points; new openings (08) rule (20 classes); catalog schema
  tw-pcces-catalog/2 with chapters[]/batches[]; plan tables gain
  spec_chapters + quality-plan chapter appendix + CSV rows. Formal
  numeric standards/frequencies remain cannot_judge until confirmed
  against the contract specification version; nothing fabricated.
- PCCES plan generator main-system module v1.2.0 (pending Frank
  confirmation, not committed/pushed): parse PCCES BOQ CSV/TSV/XML
  (XXE-rejecting, item/char caps), classify pay items against a 19-class
  seed catalog (keyword, then PCCES code prefix; unmatched =
  cannot_judge), estimate inspection lots from quantities (seed basis,
  not formal spec frequency), and generate supervision / quality /
  construction plan Markdown drafts plus quality-standard, material,
  self-inspection, supervision-sampling, owner-audit, hold-point and
  submittal tables (JSON + CSV). Endpoints `/api/pcces/catalog|example|plan`;
  homepage entry card with file/paste input and downloads. Formal
  standards/frequencies/chapters remain to be tabled division-by-division
  against the contract specification (roadmap in docs/PCCES-PLAN.md);
  drafts do not replace sign-off/audit/certification.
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

## [1.4.0](https://github.com/thorughbred78ai-svg/taiwan-qc-platform/compare/v1.0.1...v1.4.0) - 2027-01-02

### Added

- Docker one-command install, GHCR workflow on tag
- PCCES official template validation + demo case v1.4.0
- PCCES spec chapters batches 1-3 (42 chapters) v1.3.0
- PCCES BOQ to three-plan draft generator v1.2.0
- flagship audit-readiness for three-tier QC v1.1.0
- flagship-parity revamp (Primer/Linear day-night theme, i18n6 partial, local AI status gate, evidence labelling)

### Fixed

- six-language UI switching (hh-i18n-v2)
- dark mode text/background contrast (hh-dark-fix-v2)

### Other

- allow manual Docker publish
- AI discovery metadata (codemeta, CITATION.cff, llms-full, use cases)
- social preview image, llms.txt discovery links, SEO first screen
- PNG architecture diagram in README (Mermaid source kept folded)
- hh-spec-v5 personal-data + VPN access (hh-pii-v1/hh-vpn-v1)
- adopt hh-spec-v3 verification gate and qwen3.5:0.8b default
- adopt hh-spec-v2 unified spec (international standards, deploy check)
- AI handoff/governance batch (AGENTS, llms.txt, templates, Scorecard/SBOM)
- adopt taiwan-shared-crates service-core v0.1.0
- disable Renovate, keep Dependabot
- add Renovate, justfile, typos/taplo lint CI
- *(ci)* add dependabot, matrix CI, RustSec audit and release-plz workflows
- hh-vpn-v1: VPN/private-network access rules in hh-spec-v5 (WireGuard mesh/Tailscale, tailnet ACL least privilege, no public exposure, VPN != authorization). 2026-12-31.
- hh-spec-v5 (hh-pii-v1): personal-data protection checklist, `scripts/check_pii.py` DLP scanner, checker `pii:*` + verify pii-scan gate; zero-trust API / rate-limit / cumulative-anomaly guidance. 2026-12-31 fleet revamp.

- Six-language UI fix (hh-i18n-v2): unified zh-TW/en/ja/ko/fr/de switcher translating visible UI text; untranslated proper nouns/upstream data may remain original or English, cannot_judge never means safe.
- hh-spec-v3: verification gate script, AI default qwen3.5:0.8b think:false, low-cost analysis/visual rules.
