# Weld Engineering Platform

A mobile-first welding engineering investigation and evidence-collection platform.

**Collect first. Validate second. Interpret later.**

The platform establishes a verified, traceable record of welding procedure, materials, production conditions, inspection results, and supporting evidence. It does not replace the engineer.

## Current status

**Phase 0 — Architecture and Project Foundation**

## Layout

```text
constitution/     Binding project rules
plans/            Build phases, acceptance, architecture decisions
documentation/    Architecture and development notes
apps/ios          SwiftUI field application (Xcode)
apps/web-review   Deferred browser review interface
backend/rust     Authoritative engineering backend
backend/python   Specialized document and AI processing
infrastructure/   Docker and Terraform
shared/           API contracts and schemas
tests/            Integration, acceptance, and test data
```

## Stack

- Rust / Axum / Tokio / SQLx / PostgreSQL
- Swift / SwiftUI / GRDB / SQLite
- Python for OCR and extraction only
- AWS (Fargate, RDS, S3, SQS)
- OpenAPI contract owned by the Rust API

## Development environments

NorthTrace (authority) · Ghostty (agent/terminal) · Zed (review) · Xcode (Apple)

## Backend (Phase 0)

```sh
cd backend/rust
cargo test
cargo build
```

## iOS (Phase 0)

Open `apps/ios/WeldEngineering.xcodeproj` in Xcode, or:

```sh
xcodebuild -project apps/ios/WeldEngineering.xcodeproj \
  -scheme WeldEngineering \
  -destination 'generic/platform=iOS Simulator' \
  build
```

## Agent instructions

See `AGENTS.md` and `constitution/PROJECT_CONSTITUTION.md`.
