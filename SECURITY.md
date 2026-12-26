# Security Policy

## Development Status

Russy is currently in early development and has not
undergone an independent security audit.

It should not be relied upon for sensitive or
production communication at this stage.

## Reporting Vulnerabilities

Please report suspected security vulnerabilities
privately through GitHub's private vulnerability
reporting feature, when enabled.

Do not publicly disclose unresolved vulnerabilities
or publish sensitive user information.

Reports should include:

- A description of the vulnerability.
- Affected components and versions.
- Steps to reproduce the issue.
- Potential security impact.
- Relevant supporting information.

## Security Principles

- Use established cryptographic implementations.
- Delegate Matrix cryptography to the official Matrix SDK.
- Protect authentication credentials and session tokens.
- Minimize collection of personal information.
- Avoid mandatory telemetry.
- Review third-party dependencies.
- Follow responsible vulnerability disclosure practices.

## Supported Versions

No production releases are currently available.

Security support policies will be established
before the first stable release.

## Desktop sessions

Check the resolved HTTPS host before entering a password. Browser SSO uses the
SDK's temporary local callback. Use a trusted local machine. Native OAuth-only
servers are unsupported. Russy keeps one Matrix session and an SDK store
passphrase in macOS Keychain, Windows Credential Manager or Linux Secret Service.
A locked or unavailable store can prevent login. No plaintext fallback exists.

Logout drops the local credential and attempts server revocation. If revocation
fails or you forget a session locally, revoke the old device from another client.
SQLite directories remain on disk. Treat application data, OS backups, crash
reports and exported files as sensitive. Never attach them to an issue.

Room encryption describes the SDK's room state. It does not verify the identity
of every sender. Unknown encryption state blocks outgoing content. Device trust
and backup status are separate. This alpha has no interactive emoji or QR
verification. Use another trusted client to maintain recovery and verify your
backup before signing out. Enter recovery material only in the local UI.

Typing, public read receipts, membership and room metadata can reveal activity.
Only use the file picker for files you intend to share. Downloads are buffered
in memory and saved as plaintext. Do not open untrusted attachments.
