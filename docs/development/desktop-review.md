# Native desktop review

Reviewed on macOS on Apple M1 with Rust 1.100.1. The [audit and plan](desktop-audit.md)
start from 7ae778b. The images below are captures of running Iced windows.
The [capture example](../../apps/desktop/examples/capture.rs) uses the desktop
view and a temporary Matrix SDK client against a local server. Only the
example includes sample content. It bypasses production session startup and
never opens the credential vault. [Reproduction steps](setup.md#native-desktop-captures)

## Before and after

The original layout repeated identity and timestamp information for every
message. The current layout uses local dates, grouping, a read marker,
contextual actions and inline media. Screenshots use logical window sizes.
Open an image for the full-resolution capture.

| Original | Current |
| --- | --- |
| ![Original conversation with per-message cards](../screenshots/before.png) | ![Conversation with media and members at 1280 × 800](../screenshots/conversation.png) |
| ![Original homeserver prompt](../screenshots/login-before.png) | ![Russy sign-in and server discovery](../screenshots/login.png) |

| Conversation | Context |
| --- | --- |
| ![Light conversation at 1140 × 760](../screenshots/light.png) | ![Actions and selection](../screenshots/actions.png) |
| ![Missing key and authenticity warning](../screenshots/trust.png) | ![Device trust, cross-signing, backup and recovery](../screenshots/recovery.png) |
| ![Reply at 520 × 580](../screenshots/reply.png) | ![Keyboard shortcuts and scaling at 520 × 580](../screenshots/accessibility.png) |

The warning scene supplies a decryption failure and a changed identity to
the view so both states can be inspected. The [keyboard scene](../screenshots/keyboard.png)
dispatches the same app events as the quick switcher, opens an SDK timeline,
selects an event, opens and closes its action menu and prepares a reply.
It exercises the event handlers without simulating physical keystrokes.

The review also covered wrapped paragraphs, edit mode, the emoji picker,
the image viewer, the 500-event window, room creation and room details.
Captures exposed missing message glyphs on some rows and a misleading zero
member count for an absent Matrix summary. The revised views draw a native
paragraph under the selection layer and label counts from a loaded list.
Both cases were captured again after correction.

## Verification

All six checks passed on macOS. The standard workspace run passed 36 tests
across client-core (3), desktop (14) and matrix-service (19). The optional
network test was skipped in that run and passed separately against matrix.org
without credentials. The desktop debug binary also built successfully.

    cargo fmt --all
    cargo check --workspace
    cargo fmt --all --check
    cargo check --workspace --locked
    cargo test --workspace --locked
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo test --locked -p matrix-service public_discovery -- --ignored --nocapture
    cargo build --locked -p desktop

The suite exercises SDK sync and send, live relations and deduplication,
temporary SQLite session restoration, invalid tokens, encrypted sends and
file downloads. An encrypted PNG test evicts the sender’s local upload,
requires a single download for preview and full view, and compares both
decrypted byte sequences. Desktop tests cover avatar reuse, bounded requests,
grouping, scroll position on arrival, stale results, draft restoration,
keyboard navigation through dialogs, failed upload routing and contrast.

## Measurements

Each row is one debug sample of 100 synchronous constructions of the Iced
view tree on the same Mac. The example uses a warmed SDK timeline and runs
the loop before the asynchronous preview completes. The stress scene repeats
test events with distinct IDs and timestamps. Only 60 messages are rendered.

| Scene | Logical size | Total for 100 views |
| --- | --- | ---: |
| Eight events with member panel | 1280 × 800 | 34.05 ms |
| Eight events in light mode | 1140 × 760 | 28.90 ms |
| Compact reply | 520 × 580 | 20.20 ms |
| 500 projected events | 1140 × 760 | 54.64 ms |

These timings exclude layout, drawing, network latency and input handling.
They give no estimate of startup time, memory use, frame rate or speedup
over the previous desktop.

## Version 1.0.0 acceptance

The release passed 62 workspace tests on macOS. The two opt-in tests for
matrix.org discovery and KLIPY search and playback passed separately.
The [release workflow](https://github.com/jagath-sajjan/russy/actions/runs/52125028519)
built all three native packages. All three downloads matched the published
checksums. The extracted Apple Silicon app opened with Keychain and network
access deliberately blocked and displayed the locked-session recovery screen.

Two disposable accounts on a local Synapse 1.143.0 server exercised the
released Matrix service with separate SDK clients. The checks covered
password login, Space and room creation, invites, joins, permissions,
typing, receipts, Unicode reactions, replies, edits, redaction and logout.
The recipient decrypted an encrypted message and reply. File, PNG and GIF
downloads matched the original bytes. A separate device check exercised
both rejection and confirmation of a comparison, backup enablement and
recovery on a third test device. All test stores were temporary.

## Remaining coverage and limitations

- The local checks used the same SDK on both sides. Browser SSO, OS credential
  prompts, remote revocation, federation, an independent Matrix client,
  slow uploads and reconnect behavior still need the
  [manual acceptance pass](setup.md#manual-acceptance).
- Windows and Linux, OS appearance switching, screen readers, clipboard
  interoperability, drag-and-drop and physical keyboard traversal need
  platform testing. Scroll anchoring has state tests. Wheel and trackpad
  feel have not been measured.
- The SDK can buffer the response before a byte limit is checked. Image
  decoding is capped at 8192 pixels per side and a 64 MiB decoder budget.
  The viewer fits originals within 2560 pixels. Saving retains original bytes.
- Known limits include the 500-message window, 200 displayed member matches,
  in-memory drafts, one pending file and outbound verification of another
  device on the same account. Some servers require extra authentication
  for revocation. Notification controls currently affect local counts.

## Implementation history

See the [branch comparison](https://github.com/jagath-sajjan/russy/compare/7ae778b...feat/desktop-redesign)
for the complete changes, including this report.

| Commit | Scope |
| --- | --- |
| `a584e8e` | refactor(ui): establish centralized design system and system appearance |
| `2ba306c` | feat(ui): rebuild responsive shell and community navigation |
| `e6c0405` | feat(ui): group messages and anchor a selectable searchable timeline |
| `7e908d9` | feat(ui): float contextual message actions and preserve multiline drafts |
| `ab05caf` | feat(media): render SDK image previews and track attachment transfers |
| `69ba47c` | feat(ui): explain encryption warnings and support SDK device verification |
| `5504a97` | feat(ui): add account controls and searchable member profiles |
| `6d42be7` | feat(ui): redesign onboarding and persist desktop settings |
| `4f8b180` | feat(a11y): support keyboard focus, modal isolation and chat shortcuts |
| `d40b0f9` | perf(ui): batch timeline changes and render tools on demand |
| `04a105b` | refactor(ui): separate event handlers and clarify room workflows |
| `2f653c3` | fix(media): bound avatar requests and keep uploads with their rooms |
| `9e655f5` | feat(a11y): expose keyboard message menus and shortcut guidance |

## Release responsiveness follow-up

The original 5d83ca4 release renderer missed the 16.7 ms budget for a 60 Hz
display on this Mac. It also returned to the bottom after a single 100 px
scroll when adding the jump button replaced the scrollable widget. Keeping a
stable stack and observing the end of the timeline fixes that reset. The same
run emitted two boundary notifications, down from 52 scroll updates. Text
selection editors are allocated on interaction.

Intervals below are medians over 48 native redraws per interaction in a
1140 × 760 release window on Apple M1, using the 500-event test scene.
The first row used the software-only release build. The other rows came
from the same revised executable with Iced's two rendering paths.

| Renderer | Scroll | Type | Hover |
| --- | ---: | ---: | ---: |
| Original tiny-skia | 23.20 ms | 22.39 ms | 23.16 ms |
| Revised tiny-skia | 21.52 ms | 21.56 ms | 22.26 ms |
| Revised default wgpu | 16.68 ms | 16.66 ms | 16.75 ms |

The default run's 95th percentiles were 17.86, 17.36 and 17.55 ms.
Results depend on the hardware, window size and OS display pacing.
See [the replay procedure](setup.md#redraw-measurements).

### Large room lists

The same 500-event replay with 1,500 sidebar entries took 118.76 ms to build
100 views at `70c5c47` and 16.15 ms with indexed room groups and a windowed
sidebar. This metric covers constructing the widget tree before rendering.
The latter run measured median redraw intervals of 16.73 ms scrolling,
16.69 ms typing and 16.64 ms hovering. The corresponding 95th percentiles
were 17.25, 17.72 and 17.54 ms. These timings describe one local run.

A jump to row 1,080 exposed a widget state mismatch while recycling mixed
heading and room rows. The final replay passed with regular column diffing
and room IDs guarding recycled button state. I inspected the jump, keyboard
room switch and reply draft, the narrow layout and both themes. A loopback
SDK test also checks that an idle sync followed by a join and a leave
produces only the changed entries.

### Emoji and reaction follow-up

The native picker review covered quick picks, people, light-theme heart
search, six skin tones, cursor completion and insertion. Unicode 18 hand
signs rendered as boxes on this Mac, so browsing uses Emoji 17 and earlier.
Glyph coverage still depends on installed fonts. A loopback test checks
the reaction key including the skin tone, local ownership and the outgoing
SDK requests for both adding and removing reactions.

| Emoji reactions | Shortcode completion |
| --- | --- |
| ![Searchable emoji grid](../screenshots/reactions.png) | ![Completion in a narrow chat](../screenshots/completion.png) |

### Launcher identity

The [macOS icon](../screenshots/macos-icon.png) was rendered by NSWorkspace
from the extracted app bundle. The rail and launcher share the same path,
stroke and colors. macOS applies its own appearance treatment. The ICNS
round-trip included inspection at 16, 32 and 128 px. The Linux package
layout and ten Windows ICO frames were checked separately on macOS.
Windows and Linux desktop behavior still needs native testing.

### GIF playback

An encrypted SDK round trip checked the original GIF bytes, MIME type,
dimensions and the single authenticated fetch after clearing the upload
cache. In a separate native replay the inline player and full viewer
changed frames between two screenshots taken 390 ms apart. Paused
playback, reduced motion and the unopened preview each changed zero
pixels. This replay used a generated orbit animation on localhost.

### Local GIF picker

The local gallery was rendered in both themes with both pages, keyword
search, a staged GIF, a reduced-motion preview and a missing bookmark.
The 369 × 354 logical viewport exposed a hidden pager and overlapping
attachment details. The compact grid and two-line file label were
inspected again at that size. The narrow inline animation changed 1,984
pixels over 390 ms while the unplayed full-width chat poster stayed still.

### Hover hints

Hover now waits for 550 ms of stillness. A passive label uses the whole
control as an exclusion zone and flips at window edges. Emoji names are
positioned outside the five rows of choices. Moving, pressing a button,
typing, scrolling and changing window focus dismiss the label. The native
replay exercised the rail, top-right menu, composer and emoji selection.

### KLIPY

A live test of the explicit search returned twelve playable URLs for
“aurora”. A native capture displayed six results. The key prompt and
the privacy notice were checked separately at small window sizes. Tests
also check host restrictions, size limits, result order, query encoding,
late responses and keeping the original URL through preview selection.

| Original local GIFs | Hover without covering a choice |
| --- | --- |
| ![Offline reactions](../screenshots/gifs.png) | ![Hint outside emoji grid](../screenshots/emoji-hover.png) |
