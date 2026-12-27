# Development Log

Chronological record of Russy's development.

## 2026-12-26 Project Foundation

### Work Completed

- EST the Russy project.
- created the public GitHub repository.
- Init the Rust workspace.
- EST independent application components.
- Added the matrix rust SDK dependency.
- Centralized workspace metadata and dependencies.
- Verified local compilation and testing.
- Defined initial architecture decisions.
- Added cross platform CI config.

### Current Status

The project is in its foundational stage.

Matrix authentication, synchronization, messaging,
encryption, and graphical interfaces have not yet
been implemented.

### Pending Work

- Verify continuous integration results.
- Implement homeserver connectivity.
- Implement authentication.
- Implement session management.
- Implement room synchronization.
- Implement message transmission and reception.

## 2026-12-26 • M1 connectivity

Expanded matrix-service (config, client, lib, manifest and lockfile) using the existing URL dependency and empty modules. SDK 0.21 handles discovery and versions. Explicit URLs bypass discovery. HTTPS only with no HTTP redirects, so use the final endpoint for redirecting services. Local validation, mock discovery and non-Matrix rejection passed. The ignored public test resolved matrix.org to https://matrix-client.matrix.org/ and returned versions through 1.17 and feature flags. Account-specific capabilities still require login. The standard gate in this log means formatting, both workspace checks, locked tests and strict all-target Clippy.

## 2026-12-26 • M2 authentication

Added auth.rs, shared fixture.rs, module exports, keyring and SSO dependencies, lockfile and SECURITY.md. Matrix password and SSO options come from /login. Blocking credential operations run off the UI thread. Tests passed for login discovery, rejection with sanitized errors, in-memory session restoration and server logout. Browser handoff, keychain access, persistent restoration and revocation need a local account smoke test. No native OAuth or refresh flow. Failed attempts can leave unused SQLite directories.

## 2026-12-26 • M3 sync

Added sync.rs and module export. Single SDK polls use persisted tokens and throttling. The desktop must chain polls, keep cached rooms on transient errors and stop on token expiry. Joined and invited room metadata includes direct flags, avatar URIs, member and unread counts and Space links. Mock sync, expiry and backoff tests and the standard gate passed. Continuous scheduling and avatar rendering await desktop integration.

## 2026-12-26 • M4 timelines

Added chat.rs, matrix-sdk-ui and futures-util, module and lock updates. A mock /sync to timeline to send queue integration test passed, including blank message rejection, one incoming item and a successful outgoing echo. Uses SDK pagination and retries. Snapshot projection limits the display to 500 messages per open room. Memory use inside SDK caches and offline queue replay still need measurement.

## 2026-12-26 • M4 interactions

Expanded chat.rs with SDK replies, edits, redaction, reactions, read receipts and typing streams. Standard gate and incoming editability and reaction assertions passed. Mutations still need interoperable client testing.

## 2026-12-26 • M4 media

Added media.rs and timeline media sources with MIME dependency. Uploads send generic files up to 20 MiB. SDK handles media, downloads are buffered and exported in clear only at a selected new path. Standard gate and no-overwrite regression passed. Large remote downloads may exhaust memory. Live transfers unverified.

## 2026-12-26 • M5 SDK encryption

Added crypto.rs and auth, chat and media guards. SDK encrypted SQLite stores, automatic cross-signing bootstrap, optional backup and key recovery, strict shield warnings and decryption errors are wired. Unknown-state rejection and standard gate passed. Actual cross-device encryption, backup and recovery unverified. No SAS or QR verification UI, no audit. Back up keys in a trusted client before logout.

## 2026-12-26 • M6 desktop

Replaced Hello World with Iced application state and views. Updated client-core navigation and benchmark, workspace version and manifests, architecture, security, contribution and setup guides. Tab, Escape, themes, DMs, Space navigation, invitation acceptance, continuous sync, account settings and message actions wired. Standard gate passed with 16 tests including reset, stale events and page bounds. Runtime and live-account validation pending. Windows SDK linkage needs a correction after CI run 51945373922.

## 2026-12-26 • Windows CI correction

Run 51945373922 failed linking the Windows tests with LNK1181 for sqlite3.lib. Enabled Matrix SDK bundled-sqlite on Windows only in the service manifest and lockfile. Cargo tree for x86_64-pc-windows-msvc confirmed libsqlite3-sys bundled and the local standard gate passed. Remote Windows retest required.

## 2026-12-26 • M7 Spaces and room controls

Added community.rs, desktop directory and room controls and SQLite persistence coverage in fixture.rs. Native Space creation, alias and ID joins, child links, invitations, topics and power-aware kick and ban use SDK calls. Standard gate passed with 18 tests, including Space request encoding and restoration of a cached joined room and device before the next sync. Directory and moderation actions need live testing. No reparenting or power-level editing UI.

## 2026-12-26 • M8 calling investigation

Added docs/architecture/calling.md from Element Call deployment and embedding guidance. Decisions cover transport discovery, SFU and authorization prerequisites, webview isolation, permissions and an interoperability checklist. No calls ship. The standard gate passed. Media validation is blocked on a supported runtime and test infrastructure.

## 2026-12-26 • M9 local alpha packaging

Added scripts/package.py, native CI archive steps, changelog, installation guide and updated verification roadmap. Standard gate passed with 18 tests and one opt-in public check. The first build overlapped community changes and had a stale service dependency. A clean invocation of the locked release build passed. Verified the extracted arm64 bundle with codesign and plutil. The first Launch Services process was no longer present at inspection. Launching the packaged executable directly produced a 1140 × 770 window. Live account smoke test, notarization and other desktop runtime checks pending. No release published.

## 2026-12-26 • Queue recovery and polling

Updated auth, sync, chat and the SQLite regression test in matrix-service, README and architecture overview. Added a 250 ms delay between successful polls. Pause sends during restore and logout and re-enable SDK queues after initial sync or reconnection. The standard gate passed. Verified cached text, queued local echo, sync-token reuse and a single upload of the queued message after SQLite restart against loopback. The maintainer reported a successful macOS smoke test on the earlier build. Real-network disconnects still need testing.

## 2026-12-26 • Incremental updates and encrypted transport

Added three loopback regressions in matrix-service/src/fixture.rs. Live timeline updates deduplicate a repeated message and apply an edit, reaction and reply. The SDK sent a Megolm event with no plaintext message request, and an encrypted attachment upload, event decryption and download reproduced the input bytes. The mock specifically matches the media upload endpoint. Standard gate passed with 21 tests and one opt-in discovery test. These single-device fixtures do not verify cross-device key sharing or recovery.

## 2026-12-26 • Native desktop redesign

Retained Iced, Tokio, tiny-skia and the official Matrix SDK. Added semantic
themes, a responsive room browser, grouped conversations, multiline drafts,
media previews, device comparison, member profiles and local preferences.
The native capture example runs against an ephemeral account. The
[review](desktop-review.md) records screenshots, sample timings, checks
and remaining platform and two-client acceptance work.

## 2026-12-27 • Desktop 1.0

Added a GPU renderer with software fallback, incremental Matrix room updates,
bounded sidebar rendering, Unicode reactions, GIF playback and a shared
launcher icon. The [desktop review](desktop-review.md) includes timings
and native macOS captures. The hover replay checks controls and the emoji
grid with a stationary pointer and a click.

Added the private GIF library and opt-in KLIPY search. The search key is
read at runtime. The Matrix message carries the provider's original link.
Local files still use the SDK attachment flow. The [roadmap](../../ROADMAP.md)
distinguishes native CI, local verification and work requiring real accounts.
