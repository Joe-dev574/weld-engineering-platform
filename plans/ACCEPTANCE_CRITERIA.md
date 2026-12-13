# Acceptance Criteria

The developer retains authority over phase acceptance. Tests are required at every phase.

## Phase 0

Ready for developer review. Agent evidence:

- [x] Repository structure established
- [x] Rust workspace builds (`cargo test` pass)
- [x] SwiftUI application builds (`xcodebuild` simulator generic destination)
- [x] Project documentation is in place
- [x] Initial architecture decisions are recorded (ADR-001 through ADR-006)
- [x] Agent instructions are operational (`AGENTS.md`, `.cursor/rules`)

Phase acceptance remains with the developer. Do not start Phase 1 until this list is accepted.

## Phase 1

- Rust backend builds
- Database connection works
- Migrations run successfully
- API health endpoint responds
- Initial tests pass
- API contract is documented

## Phase 2

- iPhone and iPad builds succeed
- Application launches
- Records can be created and stored locally
- Local records survive application restarts
- Database migrations work
- Core navigation functions

## Phase 3

- Weld records connect to their engineering context
- Specified and actual values remain separate
- Original values and units are preserved
- Records have unique identifiers
- Provenance is retained
- Required fields are validated

## Phase 4

- Records can be captured offline
- Reconnection synchronizes pending records
- Duplicate uploads do not create duplicate records
- Conflicts are visible
- No original record is silently overwritten
- Failed uploads can be retried

## Phase 5

- Photographs can be attached to weld records
- Documents can be scanned and stored
- Evidence is preserved locally and remotely
- Original files are traceable
- Upload failures are recoverable
- Evidence provenance is retained

## Phase 6

- WPS requirements can be stored
- Actual production values can be recorded
- Comparisons are repeatable and testable
- Out-of-range values are identified
- Missing information remains explicitly unknown
- Every validation result is traceable
- No failure causation is inferred

## Phase 7

- Documents can be submitted for processing
- Extracted values include source references
- Extraction results are distinguishable from verified data
- Engineers can approve or reject proposed values
- Original documents remain unchanged
- AI restrictions are enforced

## Phase 8

- Engineers can review evidence
- Unverified information is clearly identified
- Approvals are attributable
- Reports link findings to their sources
- Changes are auditable
- An approved evidence package can be produced

## End-to-end engineering test (later phases)

Use a controlled carbon steel butt-weld example containing WPS, PQR, MTR, consumable information, production parameters, preheat/interpass, NDT, and photographs.

Verify collection, correlation, missing-data identification, specified-versus-actual comparison, source preservation, and a reviewable evidence package.

The system must not make a causal failure determination.
