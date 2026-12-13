# Project Constitution

**Status:** Binding  
**Scope:** Entire weld engineering platform  
**Change control:** Architectural changes require documented approval in `plans/ARCHITECTURE_DECISIONS.md`.

## Product identity

A mobile-first welding engineering investigation and evidence-collection platform.

This is not a production-management, weld-tracking, or quality-administration application. Its purpose is to support the engineer performing technical investigation: identify a weld, collect evidence, locate missing or conflicting information, and leave with an organized technical record.

**The platform establishes the evidence. The engineer establishes the engineering judgment.**

## Foundational principles

1. **Engineer-centric:** Designed around the welding engineer in the field.
2. **Evidence-first:** Establish facts, provenance, and data integrity before interpretation.
3. **AI-assisted, engineer-controlled:** Automate gathering and organization while retaining human engineering authority.

## Core product principle

**Collect first. Validate second. Interpret later.**

## Binding rules

1. Rust owns the backend domain and authoritative engineering records.
2. SwiftUI provides the native Apple field application.
3. PostgreSQL is the authoritative cloud database.
4. SQLite provides reliable local field persistence.
5. Original engineering evidence must be preserved.
6. Specified and actual production values must remain distinct.
7. Measured, calculated, estimated, and unknown values must remain distinct.
8. Every extracted or validated datapoint must have traceable provenance.
9. AI-generated information requires human verification.
10. The initial AI agent must not diagnose failure mechanisms or assign root causes.
11. Offline operation is a core requirement, not an optional enhancement.
12. Synchronization must never silently overwrite conflicting engineering records.
13. Every build phase requires tests and developer acceptance.
14. Architectural changes require documented approval.
15. NorthTrace remains the project source of truth.
16. Ghostty remains the primary coding-agent collaboration environment.
17. Zed is used for source inspection and code review.
18. Xcode is used for native Apple development, builds, testing, and profiling.
19. Lessons learned and implementation decisions must be recorded.
20. Build the smallest reliable system that establishes the foundation for the next phase.

## Initial-release exclusions

- Autonomous failure diagnosis
- Automated root-cause assignment
- Predictive failure claims
- Autonomous corrective-action recommendations
- Complex microservice architecture
- Kubernetes
- A large web application before the mobile workflow is proven
- Unnecessary third-party integrations
- Unverified AI-generated engineering conclusions
