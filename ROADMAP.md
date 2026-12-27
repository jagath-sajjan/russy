# Russy roadmap

## Version 1.0.0

Checked items describe implemented behavior or a completed check. Platform
builds, the [macOS visual review](docs/development/desktop-review.md) and
[real-account acceptance](docs/development/setup.md#manual-acceptance) cover
different things. Use a test account while interoperability and independent
security review remain open.

### Foundation and distribution

- [x] Establish the public Rust workspace, architecture notes and GPL license.
- [x] Integrate the Matrix Rust SDK and the native Iced desktop shell.
- [x] Verify cross-platform CI on Linux, macOS and Windows.
      [View the native builds](https://github.com/jagath-sajjan/russy/actions/runs/52091073623).
- [x] Use the same Russy mark in the community rail, app icon and packages.
- [x] Build versioned archives and generate SHA-256 checksums for matching
      release tags. Publish [v1.0.0](https://github.com/jagath-sajjan/russy/releases/tag/v1.0.0)
      and verify the downloads for all three platforms.

### Accounts, rooms and sync

- [x] Discover homeservers and login methods, validate HTTPS endpoints
      and verify public discovery against matrix.org.
- [x] Support password and browser SSO, one OS-protected session and
      local history. Test session restoration and logout with the SDK.
- [x] Load rooms and invitations, apply incremental sync changes and back
      off on errors. Stop polling when a token becomes invalid.
- [x] Navigate Spaces, nested channels and direct messages. Search rooms,
      show unread and mention counts and browse the public directory.
- [x] Provide member search, profiles, topic edits, invites and
      permission-aware moderation. Test Space creation and child filtering.

### Conversation and media

- [x] Group messages, display local times and date and unread markers,
      preserve scroll position and load earlier history.
- [x] Support multiline drafts, replies, edits, retries, redaction,
      copy actions, receipts, typing notices and loaded-message search.
- [x] Add a searchable emoji catalog, skin tones, recent choices, shortcode
      completion and reaction toggles. Check add and remove with the SDK.
- [x] Preview images, handle paste and drop, confirm transfers and retry
      failures. Test encrypted file, image and GIF round trips.
- [x] Add 12 original offline GIFs, local shortcuts, bounded playback
      and a reduced-motion option.
- [x] Offer optional KLIPY search, preview, sharing by direct link and
      click-to-play for received links. Check a live search and playback.

### Trust and privacy

- [x] Block sends while room encryption is unresolved. Explain missing
      keys and preserve authenticity warnings and verification details.
- [x] Initiate an interactive comparison with another device using the SDK.
      Expose session management, cross-signing state, backup and recovery.
- [x] Make typing indicators and automatic Matrix image previews configurable.
      Keep local GIF files and online search separate.
- [x] Check encrypted chat, attachments, device comparison, backup and
      recovery with [disposable Synapse accounts](docs/development/desktop-review.md#version-100-acceptance).

### Native interface and performance

- [x] Build a responsive four-region layout with light, dark and system
      themes, adjustable text size, density and keyboard preferences.
- [x] Support focus indicators, keyboard actions, context menus and
      delayed hover hints that stay clear of the active control.
- [x] Enable GPU rendering with software fallback. Bound decoded images,
      avatars, visible room rows and timeline work.
- [x] Record reproducible paging and redraw measurements. On the M1 test
      machine, the 500-event release replay went from about 23 ms to
      17 ms per redraw. See [method and limits](docs/development/desktop-review.md#release-responsiveness-follow-up).

## Next checks

- [ ] Validate password and SSO login, OS credential storage, restart,
      remote revocation and reconnect with real accounts on all three systems.
- [ ] Check federation, unread counts, membership, history, replies, edits,
      retries, redactions, media, reactions, typing and receipts with a
      second Matrix client.
- [ ] Verify both comparison outcomes, cross-signing, backup and recovery
      across real devices. Arrange an independent security review.
- [ ] Exercise Space management, directory joins and moderation with
      disposable accounts at different power levels.
- [ ] Test screen readers, keyboard traversal and scaling on each OS.
      Measure cold startup, sustained memory and frame times on large accounts.
- [ ] Complete KLIPY production approval and test production limits.
- [ ] Plan notarized macOS packages and publisher signing for Windows.

## Future work

- [ ] Add native OAuth, incoming and QR verification, multiple accounts
      and authenticated server capability details.
- [ ] Expand offline and low-bandwidth use, local search across history,
      pinned messages, channel organization and power-level editing.
- [ ] Validate a media runtime and infrastructure before adding calls,
      device selection, screen sharing or push-to-talk.
      See the [MatrixRTC assessment](docs/architecture/calling.md).
- [ ] Explore mobile clients, extensibility and community governance.
