# Architecture Decisions

Record approved decisions here. Proposed changes require developer approval before implementation.

## ADR-001 — Modular Rust monolith with native SwiftUI client

**Status:** Accepted  
**Date:** 2026-12-12

The platform uses a Rust-first backend (Axum, Tokio, SQLx, PostgreSQL) and a native SwiftUI iPhone/iPad application with GRDB/SQLite for offline capture. Python is limited to specialized document and AI processing. Initial hosting is AWS with ECS Fargate, RDS, S3, and SQS. Kubernetes and a microservice split are deferred.

## ADR-002 — Collect first, validate second, interpret later

**Status:** Accepted  
**Date:** 2026-12-12

The initial product is a data collection and procedure-validation platform. AI Stage 1 extracts and organizes procedure and production data as unverified proposals. Failure diagnosis is out of scope.

## ADR-003 — Provenance and original-value preservation

**Status:** Accepted  
**Date:** 2026-12-12

Every datapoint retains original value and unit, optional normalized value and unit, source, classification, and verification state. Specified and actual values are stored separately. Sync must not silently overwrite conflicts.

## ADR-004 — OpenAPI contract owned by Rust

**Status:** Accepted  
**Date:** 2026-12-12

The Rust API owns request and response types. OpenAPI is generated or maintained from that API. Swift models should be generated from the contract where practical. The iOS application must not invent competing engineering record definitions.

## ADR-005 — SQLite via GRDB for field persistence

**Status:** Accepted  
**Date:** 2026-12-12

Field storage uses SQLite through GRDB for explicit migrations, transactions, and sync control. SwiftData may be reconsidered later if it meets synchronization requirements.

## ADR-006 — Crate layout starts small

**Status:** Accepted  
**Date:** 2026-12-12

Phase 0 establishes a Rust workspace with `domain` and `api` crates only. Additional crates (`database`, `authentication`, `synchronization`, and engineering modules) are introduced when there is a clear architectural reason, not in advance of need.

## Git workflow

- Default branch: `main`
- Feature work on short-lived branches named `phase-N/short-description`
- Do not commit secrets
- Do not skip tests to land a phase
- Phase acceptance is recorded in this file or development notes after developer review
