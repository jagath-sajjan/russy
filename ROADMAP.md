# Russy Roadmap

This document outlines the planned development milestones.

The roadmap is subject to change as the project evolves.

## M0 — Project Foundation

- [x] Est project identity.
- [x] Create public repository.
- [x] Init Rust workspace.
- [x] Est component architecture.
- [x] Add Matrix Rust SDK.
- [x] Verify local compilation.
- [x] Est project documentation.
- [x] Config continuous integration.
- [ ] Verify cross platform CI.

## Alpha verification

Checked items have the test evidence described below. Open items include
implemented features that still need a real account, more coverage or runtime
acceptance. See the [test guide](docs/development/setup.md).

## M1 — Homeserver connectivity

- [x] Validate server names and explicit HTTPS URLs, discover homeservers, fetch
  versions and feature flags and handle connection errors. Covered by local mocks
  and an unauthenticated matrix.org discovery check.
- [ ] Display authenticated server capabilities beyond login methods.

## M2 — Authentication

- [x] Detect supported Matrix login methods and handle rejected passwords in mocks.
- [x] Restore a device and room from SQLite and exercise SDK logout in mocks.
- [ ] Verify password and browser SSO sign-in, OS credential storage, restart and
  remote revocation with real accounts.
- [ ] Implement native OAuth login.

## M3 — Room synchronization

- [x] Load room metadata, joined rooms and invitations in a mock sync.
- [x] Test backoff bounds and stop polling on invalid tokens.
- [ ] Verify continuous sync, unread counts, membership changes and reconnection
  across clients.

## M4 — Messaging

- [x] Exercise timeline receipt and text send through the SDK queue with a mock.
- [x] Prevent overwriting a file when exporting media.
- [ ] Validate history, retries, replies, edits, redactions, reactions, uploads,
  downloads, typing and read receipts with a second client.

## M5 — Secure messaging

- [x] Reject sends with unresolved encryption state in a unit test.
- [ ] Validate encrypted chat, encrypted attachments, SDK cross-signing bootstrap,
  key backup and recovery against another client.
- [ ] Implement interactive device verification.

## M6 — Native desktop

- [x] Build the Iced application and test navigation, page limits and session reset.
- [ ] Exercise login, composer, sidebars, settings and themes with a real account.
- [ ] Review accessibility, scaling and keyboard coverage on each platform.

## M7 — Community management

- [x] Verify Matrix Space creation request format and child filtering.
- [ ] Exercise directory search, joins, nested channel creation, invitations,
  power checks and kick and ban in a disposable Space.
- [ ] Support existing channel reorganization and power-level editing.

## M8 — Voice and video

- [x] Investigate MatrixRTC and Element Call. See [calling assessment](docs/architecture/calling.md).
- [ ] Validate a media runtime and infrastructure before adding calls, screen
  sharing, device selection or push-to-talk.

## M9 — Public alpha

- [x] Document installation, operation and known limitations.
- [x] Record a reproducible paging microbenchmark.
- [ ] Validate native release packages and runtime on each target.
- [ ] Measure startup, sustained memory use and rendering on large accounts.
- [ ] Complete security and interoperability review before publishing.

## Long-Term Objectives

- Offline first functionality.
- Low bandwidth operation.
- Local message search.
- Extensibility.
- Multiple account support.
- Mobile platform support.
- Sustainable community governance.
