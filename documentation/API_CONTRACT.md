# API Contract Strategy

The Rust backend owns the authoritative API and engineering data contracts.

## Process

1. Define backend request and response types in Rust.
2. Generate or maintain OpenAPI from the Rust API.
3. Validate the contract in automated tests.
4. Generate Swift models and API client code where practical.
5. Review contract changes across backend and Apple platforms.
6. Version API changes when compatibility requires it.

## Location

- Published contract: `shared/api-contracts/`
- JSON Schema supporting types: `shared/schemas/`

Phase 0 does not publish HTTP endpoints. Phase 1 introduces the health endpoint and the OpenAPI document generation path.

## Offline

The mobile application must be able to work with a known backend contract even when offline. A successful upload does not mean the engineering record is verified.

## Compatibility

- Additive, non-breaking changes are preferred.
- Breaking changes require a versioned path or coordinated client release.
- The iOS application must not independently invent competing record definitions.
