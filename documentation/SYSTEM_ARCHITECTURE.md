# System Architecture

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

## Apple application

Field instrument: project/component/weld identity, measurements, photography, QR scanning, voice notes, production parameters, offline operation, background sync, field verification.

## Rust backend

Authoritative engineering domain: API, project and weld management, authentication, validation, offline synchronization, audit trails, calculations, procedure/production comparison, workflow, access control, job coordination.

## Python processing

Specialized processing only: OCR, WPS/PQR extraction, ML, image processing, model APIs. Does not own the engineering database.

## Cloud (initial)

AWS: ECS Fargate, RDS PostgreSQL, S3, SQS, CloudWatch, OpenTelemetry, Cognito or compatible OIDC. Terraform for infrastructure. No Kubernetes in the initial build.

## Engineering review interface

A TypeScript/React browser interface may be introduced after the field application and backend are established. It is secondary to the native Apple application.
