# Development Notes

## 2026-12-12 — Phase 0 foundation started

Established the repository layout, constitution, architecture documents, agent instructions, Rust workspace (`domain`, `api`), and SwiftUI application skeleton.

### Decisions

- Project path: `/Users/rangerboy574/Developer/weld-engineering-platform`
- Rust crate split kept to `domain` and `api` until a persistence or auth boundary appears (ADR-006)
- SwiftUI app uses an Xcode synchronized-root project targeting iPhone and iPad
- Bundle identifier: `app.weldengineering.field`

### Build results (2026-12-12)

- `cd backend/rust && cargo test` — pass (4 tests)
- `xcodebuild -project apps/ios/WeldEngineering.xcodeproj -scheme WeldEngineering -destination 'generic/platform=iOS Simulator' build` — succeed (warning only: simulator placeholder missing OS version)

### Lessons learned

- Xcode 27 accepts `PBXFileSystemSynchronizedRootGroup` (objectVersion 77), which avoids listing every Swift file in the pbxproj.
- Command-line `generic/platform=iOS Simulator` builds succeed without a named simulator; a named destination is still required to run tests in a booted simulator.
- Phase 0 crate count should stay at `domain` + `api`. Further crates wait for a real boundary (SQLx, auth, sync).
