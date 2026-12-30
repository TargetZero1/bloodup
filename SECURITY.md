# Security Policy

## Reporting a Vulnerability

Please report security issues privately through GitHub Security Advisories on
`TargetZero1/bloodup` rather than opening a public issue.

## Security Model

- All downloads require HTTPS with TLS 1.2+ (`rustls`).
- Archive extraction is fail-closed: `SHA256SUMS` must match before staging, and
  archives containing path traversal (`..`), absolute paths, drive prefixes,
  symlinks, hardlinks, FIFOs, or device nodes are rejected.
- Archives are capped at 512 MiB and checksum files at 1 MiB.
- Toolchains are smoke-tested with a sanitized environment before switching the
  default version.
- The workspace enforces `unsafe_code = "forbid"`.
