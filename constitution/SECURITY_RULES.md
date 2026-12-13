# Security Rules

Engineering records are controlled technical evidence.

## Required controls

- Authenticated users
- Role-based access
- Secure credential storage (Keychain on Apple; no tokens in local config files)
- Encrypted transport (TLS)
- Encryption at rest in cloud storage and the database
- Controlled document access
- Immutable original evidence
- Audit history
- Record versioning
- Human approval tracking
- Traceable changes
- Secure backup and recovery

## Audit trail

Capture:

- Who created a record
- Who modified it
- What changed
- When it changed
- Original and updated values
- Who verified it
- Who approved it
- Whether the change originated from a person or an automated process

AI extraction events must also be auditable.

## Secrets

- Do not commit `.env` files, PEM keys, or cloud credentials.
- Do not log tokens, passwords, or raw identity assertions.
- Use OIDC-compatible authentication (Cognito or equivalent).
