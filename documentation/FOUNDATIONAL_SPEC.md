# WELD ENGINEERING PLATFORM
## Project Architecture, Technology Stack & Build Plan

**Document:** Foundational Project Build Specification  
**Status:** Initial Architecture — Approved Direction  
**Architecture:** Rust Backend + Native SwiftUI Application  
**Deployment:** Cloud Hosted  
**Mobile Platform:** Apple iOS / iPadOS  
**Development Environment:** NorthTrace + Ghostty + Zed + Xcode

---

# 1. Project Vision

Build a specialized weld engineering platform designed to move engineering data collection, documentation, and analysis closer to the fabrication floor.

The platform will give welding engineers the ability to collect, organize, validate, and eventually analyze welding procedure and production data directly at the point of work.

The objective is to move away from desk-bound engineering workflows, fragmented documentation, disconnected spreadsheets, and incomplete production records.

The application will establish a reliable digital engineering record for each weld, connecting:

- Base material and material traceability.
- Joint configuration and fit-up.
- Welding procedures and qualifications.
- Actual welding production parameters.
- Thermal conditions and heat input.
- Consumables and handling records.
- Welder and equipment information.
- Inspection and testing results.
- Photographic and documentary evidence.
- Service and operating conditions.

The platform must establish a trustworthy engineering evidence base before attempting to interpret defects or determine failure mechanisms.

## Core Product Principle

**Collect first. Validate second. Interpret later.**

The initial system is an engineering data collection and procedure-validation platform, not an autonomous failure-diagnosis system.

---

# 2. System Architecture

The platform will use a Rust-first backend and a native Apple application.

The initial backend will be a modular monolith rather than a collection of microservices. This keeps the architecture understandable, testable, and maintainable while leaving room for future expansion.

## High-level architecture

```text
                 ENGINEERING PLATFORM
                         |
          +--------------+--------------+
          |                             |
    APPLE APPLICATION              CLOUD BACKEND
          |                             |
    SwiftUI iPhone/iPad             Rust / Axum
          |                             |
    Local SQLite Database         Domain / API Layer
          |                             |
    Offline Data Capture          Validation Services
          |                             |
    Evidence Collection           Engineering Services
          |                             |
    Background Sync               Authentication
          |                             |
          +-------------+---------------+
                        |
                  PostgreSQL
                        |
              +---------+---------+
              |                   |
         Object Storage       Background Jobs
              |                   |
       Original Evidence      Processing Queue
                                  |
                         Python AI Services
                                  |
                    Document / OCR / Extraction
                                  |
                         Structured Results
                                  |
                         Human Verification
```

## Architectural responsibilities

### Apple application

The iPhone and iPad application is the field engineering instrument.

It is responsible for:

- Identifying projects, components, and individual welds.
- Capturing engineering measurements.
- Photographing welds, joints, equipment, and documentation.
- Scanning QR codes and identifying assets.
- Recording voice notes.
- Capturing production parameters.
- Working without an internet connection.
- Synchronizing records when connectivity returns.
- Presenting engineering information for field verification.

### Rust backend

Rust is the primary backend language and owns the authoritative engineering domain.

It is responsible for:

- API endpoints.
- Project and weld management.
- Authentication integration.
- Data validation.
- Engineering data models.
- Offline synchronization.
- Audit trails.
- Engineering calculations.
- Procedure and production comparisons.
- Workflow and approval states.
- Access control.
- Background job coordination.

### Python processing services

Python is reserved for specialized processing where its ecosystem provides a meaningful advantage.

It may handle:

- OCR and document extraction.
- AI-assisted WPS/PQR interpretation.
- Machine learning.
- Image processing.
- Specialized document parsing.
- AI model integrations.
- Experimental analytical models.

Python does not own the core engineering database or become the primary application backend.

Rust remains the authoritative system for engineering records, validation, workflow, and API contracts.

---

# 3. Technology Stack

## A. Apple application

| Component | Technology | Responsibility |
|---|---|---|
| Language | Swift | Native application development |
| UI | SwiftUI | iPhone and iPad interface |
| Local database | SQLite | Offline engineering records |
| Database access | GRDB | Transactional persistence |
| Networking | URLSession | Backend communication |
| Camera | AVFoundation | Field photography and capture |
| Document scanning | VisionKit | Document capture |
| Image analysis | Vision | Image and document processing |
| Voice capture | Speech / AVFoundation | Voice notes and transcription |
| Background operations | BackgroundTasks | Deferred synchronization |
| Secure storage | Keychain | Credentials and tokens |
| QR scanning | Vision / AVFoundation | Weld and asset identification |
| Testing | XCTest / Swift Testing | Unit and application tests |

**Database decision:** Use SQLite through GRDB for the initial field application.

The system requires predictable transactions, explicit migrations, reliable offline storage, and precise control over synchronization. These requirements make GRDB a strong initial choice.

SwiftData can be reconsidered later if its capabilities align with the application's synchronization and persistence requirements.

## B. Backend

| Component | Technology | Responsibility |
|---|---|---|
| Language | Rust | Primary backend |
| Web framework | Axum | HTTP API |
| Async runtime | Tokio | Asynchronous execution |
| Serialization | Serde | Data serialization |
| Database | PostgreSQL | Authoritative engineering data |
| Database access | SQLx | Queries and migrations |
| Middleware | Tower | HTTP middleware |
| Logging | Tracing | Structured application logging |
| API contract | OpenAPI | Swift/backend interface |
| Authentication | OIDC-compatible provider | Identity and access |
| Object storage | AWS S3 | Original evidence and files |
| Background queue | AWS SQS | Asynchronous processing |
| Caching | Redis, optional | Introduce only when needed |

## C. AI and document processing

| Component | Technology | Responsibility |
|---|---|---|
| Language | Python | Specialized processing |
| Document processing | Python libraries | PDF and document extraction |
| OCR | Appropriate OCR engine | Text recognition |
| AI integration | Model APIs | Structured extraction |
| Image processing | OpenCV / appropriate libraries | Image processing |
| Data validation | Rust | Authoritative validation |
| Processing communication | API / SQS | Service coordination |

AI-generated results must enter the system as proposed information, not accepted engineering facts.

Every extracted value must retain its source and require appropriate verification.

## D. Cloud infrastructure

Initial deployment target: AWS.

| Component | Technology | Responsibility |
|---|---|---|
| Application hosting | ECS Fargate | Backend deployment |
| Database | Amazon RDS PostgreSQL | Managed database |
| File storage | Amazon S3 | Evidence storage |
| Background processing | Amazon SQS | Processing queue |
| Containerization | Docker | Reproducible deployment |
| Infrastructure | Terraform | Infrastructure as code |
| Monitoring | CloudWatch | Operational monitoring |
| Observability | OpenTelemetry | Distributed telemetry |
| Authentication | Cognito or compatible OIDC | User authentication |

Do not introduce Kubernetes during the initial build.

Use managed cloud services where practical. Avoid operating infrastructure that does not directly improve the engineering product.

## E. Engineering review interface

A separate browser-based engineering review interface can be introduced when the field application and backend are established.

Proposed stack:

- TypeScript.
- React.
- Backend OpenAPI contract.
- Role-based access.
- Evidence review.
- Data verification.
- Engineering approval.
- Report generation.

This interface is secondary to the initial native Apple application.

---

# 4. Engineering Data Architecture

The most important architectural decision is the engineering data model.

The system must not simply collect documents. It must establish relationships between individual welds, procedures, materials, production events, measurements, and evidence.

## A. Digital weld identity

Every weld should have a unique, permanent identifier.

A weld record should connect:

- Project.
- Structure or component.
- Drawing reference.
- Weld number.
- Joint configuration.
- Material identity.
- Applicable WPS.
- Welder identity.
- Welding equipment.
- Consumable batch.
- Production events.
- Inspection records.
- Supporting evidence.

A QR code can be assigned to the weld or its associated physical work package.

Scanning the code should open the relevant engineering record.

## B. Eight engineering data domains

### 1. Base material

- Material grade and specification.
- Material thickness.
- Chemical composition.
- Carbon equivalent.
- Mechanical properties.
- Delivery condition.
- Material traceability.
- Material test report.

### 2. Joint configuration

- Joint type.
- Joint geometry.
- Groove angle.
- Root opening.
- Root face.
- Backing arrangement.
- Fit-up condition.
- Welding position.
- Restraint conditions.

### 3. Welding procedure

- WPS identification.
- PQR identification.
- Welding process.
- Transfer mode.
- Qualified thickness range.
- Qualified material range.
- Filler classification.
- Pass sequence.
- Welding progression.
- Essential variables.
- Applicable code and standard.

### 4. Thermal and production conditions

- Preheat temperature.
- Interpass temperature.
- Voltage.
- Current.
- Travel speed.
- Heat input.
- Cooling time.
- Thermal history.
- PWHT requirements and records.

### 5. Consumables

- Consumable classification.
- Manufacturer.
- Batch or lot number.
- Chemical composition where available.
- Hydrogen designation.
- Storage conditions.
- Exposure time.
- Baking and rebaking records.
- Handling history.

### 6. Production conditions

- Welder identification.
- Equipment identification.
- Calibration status.
- Welding sequence.
- Environmental conditions.
- Production interruptions.
- Recorded deviations.
- Shift and production timestamps.

### 7. Inspection and testing

- Visual inspection.
- MT.
- PT.
- UT.
- RT.
- Hardness testing.
- Tensile testing.
- Impact testing.
- Bend testing.
- Metallographic examination.
- Inspection reports and supporting images.

### 8. Service environment

- Operating temperature.
- Loading conditions.
- Vibration.
- Fatigue cycles.
- Corrosion exposure.
- Operating environment.
- Service duration.
- Relevant maintenance history.

## C. Data provenance

Every engineering datapoint must retain its provenance.

Required fields:

| Field | Purpose |
|---|---|
| Parameter | Engineering parameter |
| Original value | Value as recorded |
| Original unit | Original unit of measurement |
| Normalized value | Converted value, if applicable |
| Normalized unit | Standardized unit |
| Source | Document, instrument, person, or system |
| Source location | Page, section, record, or event |
| Recorded by | User or system |
| Timestamp | Date and time |
| Classification | Specified, measured, calculated, estimated, unknown |
| Verification | Verified, unverified, conflicting |
| Notes | Supporting context |

Never silently replace an original measurement with a converted or corrected value.

Preserve the original record and store normalized values separately.

## D. Specified versus actual

This distinction is fundamental.

The application must separately store:

- WPS specified values.
- Actual production values.
- Calculated values.
- Estimated values.
- Unknown values.

Example:

| Parameter | WPS requirement | Actual production | Status |
|---|---:|---:|---|
| Preheat | Minimum 100°C | 75°C | Deviation |
| Interpass | Maximum 250°C | 230°C | Within limit |
| Heat input | 1.2–1.8 kJ/mm | 1.95 kJ/mm | Deviation |

These are illustrative values only.

The system should identify and document discrepancies. It must not automatically conclude that a deviation caused a defect or failure.

---

# 5. AI Architecture and Boundaries

The AI system must be developed in stages.

The first agent is a procedure and process data analyzer.

It is not a failure-diagnosis agent.

## Initial AI responsibility

The initial agent should:

1. Read supplied WPS and PQR documents.
2. Identify material specifications.
3. Extract welding procedure variables.
4. Identify qualified ranges.
5. Extract production records.
6. Identify consumable information.
7. Extract inspection and testing records.
8. Organize engineering datapoints.
9. Compare specified and actual values.
10. Identify missing information.
11. Identify inconsistent records.
12. Identify values outside documented procedure limits.
13. Produce a traceable engineering evidence package.

## AI restrictions

The initial agent must not:

- Diagnose failure mechanisms.
- Assign root causes.
- Rank possible causes.
- Invent missing production values.
- Treat estimates as measured values.
- Silently alter original documentation.
- Accept its own extracted data as verified.
- Recommend corrective actions based on an assumed failure mechanism.
- Present an unsupported engineering conclusion as fact.

## AI output requirements

Each extracted finding must contain:

- Extracted parameter.
- Value.
- Unit.
- Source document.
- Source page or section.
- Extraction confidence, where available.
- Data classification.
- Verification status.
- Associated weld or component.
- Human review status.

A human engineer must be able to inspect the original evidence and approve or reject proposed values.

## Future analytical stages

The architecture should allow additional agents to be introduced later.

| Stage | Responsibility |
|---|---|
| 1. Procedure analysis | Collect and validate engineering data |
| 2. Defect analysis | Classify physical observations |
| 3. Metallurgical analysis | Interpret microstructure and test results |
| 4. Failure analysis | Evaluate competing failure hypotheses |
| 5. Engineering review | Review and approve conclusions |

Each stage receives an appropriately approved evidence package from the preceding stage.

Only Stage 1 is in the initial build scope.

---

# 6. Mobile Application Design

The mobile application must be designed for actual fabrication-floor conditions.

It should prioritize speed, clarity, reliability, and minimal typing.

## Initial application modules

### Dashboard

- Active projects.
- Recent weld records.
- Outstanding engineering tasks.
- Unsynchronized records.
- Records awaiting verification.

### Weld identification

- Scan QR code.
- Search weld number.
- Select project.
- Open component record.
- Display associated WPS and material information.

### Evidence capture

- Photograph welds and joints.
- Scan documents.
- Capture voice notes.
- Attach existing files.
- Record measurements.
- Add contextual notes.

### Production parameters

- Preheat.
- Interpass.
- Current.
- Voltage.
- Travel speed.
- Heat input.
- Consumable identification.
- Welder and equipment information.

### Engineering records

- WPS/PQR information.
- Material records.
- Production history.
- Inspection results.
- Supporting evidence.

### Data review

- Missing information.
- Conflicting records.
- Unverified measurements.
- Procedure deviations.
- Human verification and approval.

## Offline-first operation

Offline functionality is mandatory.

An engineer must be able to:

- Open previously synchronized project records.
- Identify a weld.
- Capture new measurements.
- Take photographs.
- Scan documentation.
- Record notes.
- Save evidence locally.

When connectivity returns, the application synchronizes automatically or when requested.

### Synchronization principles

- Globally unique record identifiers.
- Idempotent uploads.
- Versioned records.
- Explicit synchronization status.
- Retry handling.
- Conflict detection.
- No silent overwrites.
- Preservation of original evidence.

Suggested synchronization states:

- Pending.
- Uploading.
- Uploaded.
- Verified.
- Attention required.

A successful upload must not automatically mean that the engineering record has been verified.

Local originals should not be deleted simply because an upload appears successful.

---

# 7. Backend Structure

Use a Rust workspace with a modular monolith architecture.

Suggested initial structure:

```text
backend/
  rust/
    Cargo.toml

    crates/
      api/
      domain/
      database/
      authentication/
      synchronization/
      projects/
      welds/
      materials/
      procedures/
      production/
      engineering/
      validation/
      evidence/
      audit/
      workflows/

  python/
    document_processing/
    ai_extraction/
    vision/
    tests/
```

### Responsibilities

**api**

HTTP endpoints, request handling, and API documentation.

**domain**

Core engineering entities, types, and business rules.

**database**

PostgreSQL connections, SQLx queries, migrations, and persistence.

**authentication**

User identity, permissions, and authorization integration.

**synchronization**

Mobile synchronization, idempotency, versioning, and conflict handling.

**projects / welds / materials / procedures**

Primary engineering records.

**production**

Actual production events and parameter records.

**engineering**

Engineering calculations and domain-specific services.

**validation**

Procedure comparisons, data validation, and consistency checks.

**evidence**

Document metadata, file references, hashes, and evidence relationships.

**audit**

Immutable audit events and traceability.

**workflows**

Review, verification, and approval states.

Start with a manageable number of crates. Split modules into separate crates when there is a clear architectural reason rather than creating unnecessary complexity.

---

# 8. API and Data Contracts

The Rust backend owns the authoritative API and engineering data contracts.

The iOS application must not independently invent or maintain competing definitions of engineering records.

Use OpenAPI to define the API contract.

Recommended process:

1. Define backend request and response types.
2. Generate or maintain OpenAPI documentation from the Rust API.
3. Validate the contract in automated tests.
4. Generate Swift models and API client code where practical.
5. Ensure changes are reviewed across both platforms.
6. Version API changes when compatibility requires it.

The mobile application should be able to work with a known backend contract even when offline.

Data migrations must be versioned on both the local SQLite database and PostgreSQL.

---

# 9. Security, Audit, and Data Integrity

Engineering records must be treated as controlled technical evidence.

Initial requirements:

- Authenticated users.
- Role-based access.
- Secure credential storage.
- Encrypted transport.
- Appropriate cloud encryption at rest.
- Controlled document access.
- Immutable original evidence.
- Audit history.
- Record versioning.
- Human approval tracking.
- Traceable changes.
- Secure backup and recovery.

The audit trail should capture:

- Who created a record.
- Who modified it.
- What changed.
- When it changed.
- Original and updated values.
- Who verified it.
- Who approved it.
- Whether the change originated from a person or automated process.

AI extraction events must also be auditable.

---

# 10. Repository Structure

Suggested project repository:

```text
weld-engineering-platform/

  constitution/
    PROJECT_CONSTITUTION.md
    ENGINEERING_DATA_RULES.md
    AI_BOUNDARIES.md
    SECURITY_RULES.md

  plans/
    BUILD_PHASES.md
    ACCEPTANCE_CRITERIA.md
    ARCHITECTURE_DECISIONS.md

  documentation/
    SYSTEM_ARCHITECTURE.md
    DATA_MODEL.md
    API_CONTRACT.md
    SYNC_DESIGN.md
    AI_WORKFLOW.md
    DEVELOPMENT_NOTES.md

  apps/
    ios/
    web-review/

  backend/
    rust/
    python/

  infrastructure/
    docker/
    terraform/

  shared/
    schemas/
    api-contracts/

  tests/
    integration/
    acceptance/
    test-data/

  README.md
```

The Constitution defines non-negotiable project rules.

The build plan defines the sequence of implementation.

Acceptance criteria define what must be demonstrated before a phase is complete.

Development notes record lessons learned, issues, decisions, and changes.

---

# 11. Development Environment and Working Workflow

The development workflow uses four distinct responsibilities.

## NorthTrace — Project Source of Truth

NorthTrace is the central project authority and connects to the AI coding agent.

It contains or governs:

- Project Constitution.
- Architecture.
- Build phases.
- Tasks.
- Acceptance criteria.
- Development notes.
- Lessons learned.
- Agent instructions.
- Project decisions.

The coding agent must consult the relevant project instructions before beginning work.

No agent should independently redefine the architecture or bypass established project constraints.

## Ghostty — Agent Collaboration Environment

Ghostty is the primary terminal and agent interaction environment.

Responsibilities:

- Run the coding agent.
- Execute terminal commands.
- Run Rust and Cargo operations.
- Run tests and builds.
- Manage Git.
- Run Docker commands.
- Inspect logs.
- Execute development scripts.

Ghostty should remain the primary place where direct coding-agent collaboration takes place.

Keep the terminal workflow visible and comfortable, with room to inspect command output while the agent is working.

## Zed — Code Inspection and Review

Zed is the lightweight companion editor.

Responsibilities:

- Inspect source files.
- Review agent-generated code.
- Compare changes.
- Inspect project structure.
- Review configuration files.
- Make targeted edits when appropriate.
- Examine documentation and development notes.

Zed is not the source of truth for project governance. It is the code review and editing environment.

## Xcode — Native Apple Development

Xcode remains the authoritative native Apple development environment.

Responsibilities:

- Open and manage the iOS project.
- Configure signing and capabilities.
- Manage Apple platform dependencies.
- Run iPhone and iPad simulators.
- Build the SwiftUI application.
- Run XCTest and Swift Testing.
- Profile performance with Instruments.
- Validate camera, document scanning, and platform integrations.
- Perform final native application testing.

## Development responsibility map

| Environment | Primary responsibility |
|---|---|
| NorthTrace | Project authority and AI agent instructions |
| Ghostty | Agent collaboration and terminal execution |
| Zed | Source code inspection and review |
| Xcode | Native Apple builds, testing, and profiling |

### Agent operating rules

Before starting a task, the agent must:

1. Read the project Constitution.
2. Read the relevant build phase.
3. Read current tasks and acceptance criteria.
4. Review applicable architecture decisions.
5. Review relevant development notes.
6. Identify files it intends to modify.
7. Explain its implementation approach when the task requires architectural changes.

After completing a task, the agent must:

1. Report changed files.
2. Explain implementation decisions.
3. Run required tests.
4. Report build results.
5. Identify outstanding issues.
6. Update development notes.
7. Record new lessons learned.
8. Confirm acceptance criteria.

The developer retains authority over architecture changes and phase acceptance.

---

# 12. Phased Build Plan

Build the platform incrementally. Each phase must have a defined outcome and acceptance criteria.

Do not begin the next phase until the current phase has been reviewed and approved.

## Phase 0 — Architecture and Project Foundation

**Objective:** Establish the project structure and development rules.

Tasks:

- Create repository structure.
- Establish Constitution.
- Establish architecture documentation.
- Define engineering data principles.
- Define AI restrictions.
- Establish Rust workspace.
- Establish SwiftUI project.
- Define API contract strategy.
- Establish Git workflow.
- Define phase acceptance process.

Acceptance criteria:

- Repository structure established.
- Rust workspace builds.
- SwiftUI application builds.
- Project documentation is in place.
- Initial architecture decisions are recorded.
- Agent instructions are operational.

## Phase 1 — Rust Backend Foundation

**Objective:** Establish the authoritative backend.

Tasks:

- Create Axum application.
- Configure Tokio.
- Configure SQLx.
- Establish PostgreSQL.
- Create initial migrations.
- Implement health endpoint.
- Establish error handling.
- Establish structured logging.
- Define initial domain types.
- Establish OpenAPI documentation.
- Add automated tests.

Acceptance criteria:

- Rust backend builds.
- Database connection works.
- Migrations run successfully.
- API health endpoint responds.
- Initial tests pass.
- API contract is documented.

## Phase 2 — Native SwiftUI Foundation

**Objective:** Establish the field application.

Tasks:

- Create SwiftUI application structure.
- Establish navigation.
- Configure GRDB and SQLite.
- Create local database migrations.
- Implement project records.
- Implement weld identification.
- Implement basic engineering record creation.
- Establish reusable field input components.
- Configure Keychain integration.

Acceptance criteria:

- iPhone and iPad builds succeed.
- Application launches.
- Records can be created and stored locally.
- Local records survive application restarts.
- Database migrations work.
- Core navigation functions.

## Phase 3 — Engineering Data Model

**Objective:** Establish the initial engineering record system.

Tasks:

- Implement project entity.
- Implement component entity.
- Implement weld entity.
- Implement material entity.
- Implement WPS and PQR entities.
- Implement production event records.
- Implement measurement records.
- Implement evidence metadata.
- Implement provenance fields.
- Implement verification states.

Acceptance criteria:

- Weld records connect to their engineering context.
- Specified and actual values remain separate.
- Original values and units are preserved.
- Records have unique identifiers.
- Provenance is retained.
- Required fields are validated.

## Phase 4 — Offline Synchronization

**Objective:** Make the mobile application dependable in the field.

Tasks:

- Implement sync queue.
- Implement record versioning.
- Implement idempotent uploads.
- Implement retry handling.
- Implement conflict detection.
- Implement synchronization status.
- Implement backend reconciliation.
- Test offline and reconnect scenarios.

Acceptance criteria:

- Records can be captured offline.
- Reconnection synchronizes pending records.
- Duplicate uploads do not create duplicate records.
- Conflicts are visible.
- No original record is silently overwritten.
- Failed uploads can be retried.

## Phase 5 — Evidence Capture and Cloud Storage

**Objective:** Make the application a practical engineering evidence instrument.

Tasks:

- Camera integration.
- Document scanning.
- QR identification.
- Voice notes.
- Image metadata.
- File attachments.
- Local evidence storage.
- S3 integration.
- Secure upload.
- Evidence hashing.
- Evidence-to-weld relationships.

Acceptance criteria:

- Photographs can be attached to weld records.
- Documents can be scanned and stored.
- Evidence is preserved locally and remotely.
- Original files are traceable.
- Upload failures are recoverable.
- Evidence provenance is retained.

## Phase 6 — Procedure and Production Validation

**Objective:** Compare actual production records against applicable engineering requirements.

Tasks:

- Implement WPS data structures.
- Implement qualified ranges.
- Implement production parameter records.
- Implement unit normalization.
- Implement validation rules.
- Implement specified-versus-actual comparisons.
- Identify missing values.
- Identify incomplete records.
- Identify conflicting values.
- Generate validation results.

Acceptance criteria:

- WPS requirements can be stored.
- Actual production values can be recorded.
- Comparisons are repeatable and testable.
- Out-of-range values are identified.
- Missing information remains explicitly unknown.
- Every validation result is traceable.
- No failure causation is inferred.

## Phase 7 — Python Document Processing and AI Extraction

**Objective:** Introduce controlled AI-assisted engineering data extraction.

Tasks:

- Establish Python processing environment.
- Implement document ingestion.
- Implement OCR and extraction.
- Process WPS/PQR documents.
- Extract material records.
- Extract production records.
- Associate extracted values with source locations.
- Return structured extraction proposals.
- Implement human verification workflow.
- Record extraction confidence and processing history.

Acceptance criteria:

- Documents can be submitted for processing.
- Extracted values include source references.
- Extraction results are distinguishable from verified data.
- Engineers can approve or reject proposed values.
- Original documents remain unchanged.
- AI restrictions are enforced.

## Phase 8 — Engineering Review and Reporting

**Objective:** Establish a controlled engineering review process.

Tasks:

- Implement engineering review states.
- Implement approval workflows.
- Implement missing-information reports.
- Implement procedure deviation reports.
- Implement evidence packages.
- Implement audit history.
- Establish report export.
- Introduce the browser-based review interface if justified.

Acceptance criteria:

- Engineers can review evidence.
- Unverified information is clearly identified.
- Approvals are attributable.
- Reports link findings to their sources.
- Changes are auditable.
- An approved evidence package can be produced.

---

# 13. Testing Strategy

Testing is required at every phase.

## Rust

- Unit tests for domain logic.
- Integration tests for API endpoints.
- Database migration tests.
- Validation rule tests.
- Synchronization tests.
- Authentication and authorization tests.
- Serialization and API contract tests.

## Swift

- Unit tests.
- Local database tests.
- Synchronization tests.
- UI tests.
- Offline behavior tests.
- Camera and document scanning tests.
- iPhone and iPad layout tests.
- Accessibility tests.

## Python

- Document extraction tests.
- OCR accuracy tests.
- Structured output validation.
- Source attribution tests.
- Error handling tests.
- Human verification workflow tests.

## End-to-end engineering test

Use a controlled carbon steel butt-weld example containing:

- WPS.
- PQR.
- Material test report.
- Consumable information.
- Actual production parameters.
- Preheat and interpass records.
- NDT report.
- Photographic evidence.

Verify that the platform can collect and correlate the available information, identify missing data, compare specified and actual values, preserve source references, and produce a reviewable evidence package.

The system must not make a causal failure determination.

---

# 14. Initial Scope Restrictions

To protect the project from unnecessary complexity, the initial release will not include:

- Autonomous failure diagnosis.
- Automated root-cause assignment.
- Predictive failure claims.
- Autonomous corrective-action recommendations.
- Complex microservice architecture.
- Kubernetes.
- A large web application before the mobile workflow is proven.
- Unnecessary third-party integrations.
- Unverified AI-generated engineering conclusions.

The initial product must prove that it can collect, preserve, organize, and validate reliable welding engineering data.

---

# 15. Long-Term Product Direction

Once the initial data platform is established, the architecture can support more advanced engineering capabilities.

Potential future capabilities:

- Defect classification.
- Metallurgical data interpretation.
- HAZ analysis.
- Heat input and cooling-time analysis.
- Carbon equivalent calculations.
- Hydrogen control assessment.
- Consumable handling analysis.
- Thermal history reconstruction.
- Failure mechanism evaluation.
- Engineering knowledge retrieval.
- Controlled technical report generation.

These capabilities should be introduced only after the underlying evidence and data architecture are reliable.

The long-term objective is an engineering platform that connects field observations, production conditions, metallurgical information, and engineering judgment into one traceable system.

---

# 16. Foundational Development Rules

The following principles govern the project:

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

---

# Final Architectural Decision

**Primary stack:**

- Rust — backend and engineering domain.
- Swift / SwiftUI — native iPhone and iPad application.
- GRDB / SQLite — local persistence.
- PostgreSQL — authoritative engineering database.
- Axum / Tokio / SQLx — Rust backend infrastructure.
- Python — specialized AI and document processing.
- AWS — cloud hosting and storage.
- Docker — application packaging.
- Terraform — infrastructure management.
- OpenAPI — backend/mobile contract.

**Development workflow:**

- NorthTrace — project authority and AI agent connection.
- Ghostty — agent collaboration and terminal.
- Zed — code inspection and review.
- Xcode — Apple application development and testing.

**Initial product objective:**

Build a dependable field-based welding engineering data platform that establishes a verified, traceable record of the welding procedure, materials, production conditions, inspection results, and supporting evidence.

Do not attempt to build the entire future analytical platform in the first release.

Establish the engineering evidence foundation first. Everything that follows will depend on its accuracy, traceability, and integrity.
