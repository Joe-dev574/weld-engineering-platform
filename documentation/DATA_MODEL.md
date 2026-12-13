# Data Model

Phase 0 defines principles. Entities are implemented in Phase 3.

## Planned entities

- **Project** — fabrication or investigation context
- **Component** — structure or part within a project
- **Weld** — permanent digital weld identity
- **Material** — base material identity and traceability
- **Procedure** — WPS and PQR records and qualified ranges
- **ProductionEvent** — actual welding production
- **Measurement** — a single engineering datapoint with provenance
- **Evidence** — file metadata, hashes, and relationships
- **Verification** — human review state for a value or record

## Measurement shape (normative)

See `constitution/ENGINEERING_DATA_RULES.md`. Implementations must preserve original value/unit separately from normalized value/unit, and must classify each value as specified, measured, calculated, estimated, or unknown.

## Identifier policy

Use globally unique identifiers (UUID v4 or equivalent) for records created on device or server. Identifiers never change after assignment.

## Migrations

PostgreSQL and SQLite migrations are versioned independently and must remain compatible with the OpenAPI contract version in use by the field application.
