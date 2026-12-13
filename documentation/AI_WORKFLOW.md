# AI Workflow

Python services consume documents from object storage via a processing queue. They return structured extraction proposals. Rust stores proposals as unverified values with source location, confidence, and human-review state.

See `constitution/AI_BOUNDARIES.md`.

Phase 7 introduces the processing environment. Until then, no extraction service is deployed.
