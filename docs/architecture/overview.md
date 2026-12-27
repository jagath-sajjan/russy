# Desktop architecture

The Iced application in apps/desktop owns the screen state, Tokio tasks, native
file pickers and session lifecycle. A session generation guards sync results.
A separate room generation guards timeline snapshots, media updates and replies.
Changing rooms drops the stream handles. Logout discards the UI state before
revoking the SDK session. Closing the window retains the session.

client-core holds pure navigation and timeline paging rules. matrix-service owns
connection validation, the HTTPS transport, Matrix authentication, keyring
access, SQLite-backed SDK clients, synchronization, encryption, timelines and
media. Both libraries are independent of Iced.

The client restores a single Matrix session and renders the cached room list
before starting long polling. Only one cancellable sync request chain runs
per session. Idle batches stay on the worker. After the first successful poll,
the desktop receives changed rooms and removals. Reconnects and global
account data refresh the full list, including direct-message classifications.
After successful polls, Russy pauses for 250 ms to bound the request rate.
Restored send queues resume after a successful sync. The SDK can then send
queued events even when their rooms are closed.
Transient errors preserve the last room list and delay retries up to 64 seconds.
Unknown tokens stop the loop. The SDK manages event identity, local echoes,
send queue storage and encrypted-room processing. Each active timeline update
projects up to 500 messages. The desktop lays out at most 60 at a time.
History beyond this window and full-text indexing are outside version 1.0.

No Russy service is involved. Room membership, invitations and Space links are
Matrix state. See [security notes](../../SECURITY.md) before testing.

## Desktop modules

- `main.rs` boots Iced and routes the events defined in `event.rs`.
  `session.rs`, `conversation.rs`, `directory.rs`, `rooms.rs`, `compose.rs`
  and `security.rs` handle their respective state transitions. Per-room
  draft completions carry both the original room and the session generation.
- `design.rs` defines palette roles, type, dimensions, spacing and widget
  styles. `icons.rs` draws original line art with tiny-skia. These drawings
  are licensed with the project under GPL-3.0-only. No external icon pack
  or font is bundled. `view/` contains the responsive shell, navigation,
  timeline, editor, media, dialogs, account and onboarding views.
- `keys.rs` and `view/access.rs` handle shortcuts, keyboard activation and
  modal isolation. `preferences.rs` reads and writes the local
  `appearance.json` asynchronously. Names, credentials and chat data stay
  out of the preference file.
- `history.rs` anchors a page on arrival, indexes loaded replies and reuses
  local date labels and read-only selection buffers. The SDK subscription
  starts with a snapshot and applies ordered diffs in ready batches of up
  to 16 before projecting a new window.
- `room_list.rs` indexes room IDs, section order and unread counts. Above
  80 rows, the sidebar renders a window with ten rows of overscan on each
  side. Filtering still runs over every room in the chosen section.
- `emoji.rs` manages the picker, recent choices and cursor-aware completion.
  The local index in `emoji/catalog.rs` uses Unicode names and shortcodes.
  The grid builds at most 45 choices per page. Matrix reactions retain their
  exact key, count and ownership so the SDK can toggle the right annotation.
- `avatars.rs` maintains a per-session queue with up to four active requests
  and 192 cached entries. `transfer.rs` limits the page to 20 inline images
  and two concurrent preview tasks. Leaving the page drops unneeded loads.
  Media goes through matrix-service and the SDK. Decoding runs on workers.
- `gifs.rs` keeps six stills and one moving preview on the current picker
  page. Two jobs prepare the stills. Hover waits 140 ms before decoding.
  A page ticket rejects late completions after search, navigation or logout.
  The pending attachment and preview share one snapshot. `gifs/library.rs`
  saves the local file paths to `gif-bookmarks.json` in Russy's platform
  data directory with an atomic replacement. The SDK only receives the
  chosen file name and bytes after explicit upload.
- `gifs/klipy.rs` requests online results only after explicit submission.
  It preserves provider order, fetches up to six stills on a page and
  uses a smaller rendition for the active hover preview. The original
  URL travels through the Matrix text queue. A recipient must explicitly
  request playback. Only HTTPS media on `static.klipy.com` is eligible,
  with redirects disabled and bounded responses. KLIPY has no disk cache.
- `animation.rs` checks GIF frame metadata before decoding, with limits of
  200 frames, 4,194,304 pixels per frame, 96 million source pixels in total
  and 24 MiB of retained frame data per active animation. Oversized loops
  fall back to a still when possible. The player in `view/player.rs` schedules
  local redraws no faster than 20 fps and stops scheduling while paused,
  offscreen or unfocused. No application-wide animation subscription runs.
- `matrix-service/src/verification.rs` coordinates SDK verification with
  another device of the same account. The UI sends the comparison decision
  through a one-shot channel and reports success only on SDK completion.

See the [design audit](../development/desktop-audit.md) and
[native review](../development/desktop-review.md) for tradeoffs and coverage.
