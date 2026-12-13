# Synchronization Design

Offline functionality is mandatory. Detailed implementation is Phase 4.

## Field requirements

An engineer must be able to open previously synchronized records, identify a weld, capture measurements, take photographs, scan documentation, record notes, and save evidence locally without a network.

## Principles

- Globally unique record identifiers
- Idempotent uploads
- Versioned records
- Explicit synchronization status
- Retry handling
- Conflict detection
- No silent overwrites
- Preservation of original evidence

## Suggested states

- Pending
- Uploading
- Uploaded
- Verified
- Attention required

A successful upload is not verification. Local originals are not deleted because an upload appears successful.
