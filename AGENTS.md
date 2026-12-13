# Agent instructions

This repository is the weld engineering platform. NorthTrace is the project authority. The files in `constitution/`, `plans/`, and `documentation/` are the in-repo source of truth for architecture, phases, and rules.

## Product principle

Collect first. Validate second. Interpret later.

The initial system is an engineering data collection and procedure-validation platform, not an autonomous failure-diagnosis system.

## Before you work

1. Read `constitution/PROJECT_CONSTITUTION.md`.
2. Read the current phase in `plans/BUILD_PHASES.md`.
3. Read matching criteria in `plans/ACCEPTANCE_CRITERIA.md`.
4. Review `plans/ARCHITECTURE_DECISIONS.md` for architectural work.
5. Review `documentation/DEVELOPMENT_NOTES.md`.

Do not start Phase N+1 until Phase N has been reviewed and accepted.

## After you work

Report changed files, decisions, test and build results, outstanding issues, and whether acceptance criteria are met. Update development notes and lessons learned.

## Stack (do not substitute)

| Layer | Technology |
|---|---|
| Backend | Rust, Axum, Tokio, SQLx, PostgreSQL |
| Field app | Swift, SwiftUI, GRDB, SQLite |
| Processing | Python (OCR, extraction, specialized AI only) |
| Cloud | AWS (ECS Fargate, RDS, S3, SQS), Docker, Terraform |
| Contract | OpenAPI owned by the Rust API |

Do not introduce Kubernetes, a microservice fleet, or a large web app before the mobile workflow is proven.

## Development environments

| Environment | Responsibility |
|---|---|
| NorthTrace | Project authority and agent instructions |
| Ghostty | Agent collaboration and terminal execution |
| Zed | Source inspection and review |
| Xcode | Native Apple builds, testing, and profiling |

## Scope restrictions

Do not implement autonomous failure diagnosis, root-cause assignment, predictive failure claims, or unverified AI engineering conclusions.
