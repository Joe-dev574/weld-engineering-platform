# Build Phases

Build incrementally. Do not begin the next phase until the current phase has been reviewed and approved.

## Current phase

**Phase 0 — Architecture and Project Foundation** (implemented; awaiting developer acceptance)

## Phase 0 — Architecture and Project Foundation

**Objective:** Establish the project structure and development rules.

Tasks:

- Create repository structure
- Establish Constitution
- Establish architecture documentation
- Define engineering data principles
- Define AI restrictions
- Establish Rust workspace
- Establish SwiftUI project
- Define API contract strategy
- Establish Git workflow
- Define phase acceptance process

## Phase 1 — Rust Backend Foundation

Axum application, Tokio, SQLx, PostgreSQL, migrations, health endpoint, error handling, tracing, initial domain types, OpenAPI, automated tests.

## Phase 2 — Native SwiftUI Foundation

Application structure, navigation, GRDB/SQLite, local migrations, project and weld records, field input components, Keychain.

## Phase 3 — Engineering Data Model

Project, component, weld, material, WPS/PQR, production events, measurements, evidence metadata, provenance, verification states.

## Phase 4 — Offline Synchronization

Sync queue, versioning, idempotent uploads, retries, conflict detection, sync status, backend reconciliation.

## Phase 5 — Evidence Capture and Cloud Storage

Camera, document scanning, QR, voice notes, local evidence, S3, hashing, evidence-to-weld relationships.

## Phase 6 — Procedure and Production Validation

WPS structures, qualified ranges, production parameters, unit normalization, specified-versus-actual comparison. No failure causation.

## Phase 7 — Python Document Processing and AI Extraction

Document ingestion, OCR, structured proposals, human verification. AI restrictions enforced.

## Phase 8 — Engineering Review and Reporting

Review states, approvals, missing-information and deviation reports, evidence packages, audit history, optional browser review interface.
