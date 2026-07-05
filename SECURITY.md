# Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 0.1.x   | Yes       |

## Reporting a Vulnerability

If you discover a security vulnerability in PocketDB, please report it responsibly.

**Do not open a public GitHub issue for security vulnerabilities.**

Instead, please email: **contact@muhammadfiaz.com**

Include:
- Description of the vulnerability
- Steps to reproduce
- Potential impact
- Suggested fix (if any)

## Response Timeline

- **Acknowledgment**: Within 48 hours
- **Initial assessment**: Within 1 week
- **Fix or mitigation**: Within 30 days for critical issues

## Security Considerations

PocketDB is an embedded database. Key security notes:

- **No network exposure** — PocketDB runs in-process, no network listeners
- **No authentication layer** — access control is the host application's responsibility
- **File permissions** — protect `.pdb` files with OS-level permissions
- **No unsafe code** — enforced via `#![forbid(unsafe_code)]`
- **Integer overflow** — checked arithmetic in serialization paths
- **Malformed input** — validated during deserialization with proper error handling

## Best Practices

- Run PocketDB with least-privilege file permissions
- Validate all input before inserting into the database
- Use transactions for multi-document operations
- Enable WAL mode for crash recovery
- Regular backups via `backup_to()` or JSON export
