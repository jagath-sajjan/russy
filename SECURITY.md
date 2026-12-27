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

Include the exact version from **Settings → About Russy**, your operating
system and the installation source in private reports. Version 1.0.0 has
no automatic updater. Check [GitHub Releases](https://github.com/jagath-sajjan/russy/releases)
for newer builds and review the release notes before upgrading.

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

## Rooms and device trust

Room encryption describes the SDK’s room state. Unknown encryption state
blocks outgoing content. A decrypted message can still have a sender
authenticity warning. Inspect the warning for the SDK’s reason. A missing
message key may become available through backup or another session. Retry
uses the keys available to this device. Some history may remain unavailable.

In **Devices**, Russy can start a verification with another known device on
your account. Only confirm if the device is yours and every emoji or number
matches in order. Reject a mismatch. QR verification and accepting incoming
requests are unsupported. Device sign-out can require extra authentication
in another client. Verify your backup independently before signing out. Enter
recovery material only in the local UI.

## Activity and attachments

Typing, public read receipts, membership and room metadata can reveal
activity. Privacy settings control typing and automatic inline previews.
Avatars are fetched separately. Preferences persist in the platform config
directory. Room drafts and staged files stay in the running application.

Only confirm files you intend to share. Matrix media requests use SDK
authentication and decryption. Downloads buffer in memory and save decrypted
bytes to a new path. Russy never launches a download. Treat saved files as
sensitive and avoid opening untrusted attachments.

## Optional GIF search

Russy only reads the RUSSY-CROSS setting from the selected environment
file. Keep this file private. Search sends your query to KLIPY. Previews
and playback contact its media host directly, exposing the requesting IP
address. Matrix credentials and room details are never sent to KLIPY.
The shared URL identifies public content even in an encrypted room.
Local GIF shortcuts persist across logins as file paths in the OS profile.
