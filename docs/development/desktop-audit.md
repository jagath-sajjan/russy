# Russy desktop audit and implementation plan

Baseline commit 7ae778b. Source audit performed before changing the interface.
The user profile and credential vault are outside the visual test fixture.

| Area | Findings | Implementation order |
| --- | --- | --- |
| Foundations | Two stock Iced palettes, mixed padding and sizes, primary fill for selection, little differentiation of hover, muted, error and progress. No OS appearance, scaling, or shared icon system. | 1. Define semantic palettes, type, dimensions, controls, original line icons, focus and avatar primitives. |
| Shell | Fixed 76 + 238 px columns and 800 px minimum, extra center padding, no independent member area. Notices push content down. | 2. Adaptive rail, collapsible sidebar, header, main surface and optional inspector. |
| Navigation | Repeated text buttons, ungrouped invites and DMs, two-letter Spaces, clipped names and account ID, no mentions or room menus. The explore form mixes directory, join and creation. | 3. Compact rail, Space hierarchy, search, room rows, badges, menus and clearer room actions. |
| Chat | Each row is a button with a full ID, UTC date, status and padding. Replies scan all events. No selection of text, day or read boundary. Window shifts on append and snaps while reading. | 4. Group by author and local time, anchor the visible page, preserve history and make references navigable. |
| Actions | Selected row inserts another row above input. One reaction, no clipboard or keyboard equivalent. | 5. Overlay toolbar and menus, emoji choices, explicit destructive confirmation and permission checks. |
| Writing | Single line, drafts and replies lost on room change, editing replaces draft, no upload feedback. | 6. Multiline composer, configurable send key, contextual preview and per-room drafts. |
| Media | Avatar fetched per opening, no cache. Attachments sent as binary, no previews, type or size. Downloads buffer in memory. | 7. SDK-mediated previews, capped decoding and cache, upload feedback, safe saving, retry and viewer. |
| Security | Strict SDK shields collapsed to generic text, all decryption failures attributed to missing keys. Backup download after decryption failure already configured. Device summary uses debug output. | 8. Separate room encryption, message shields, missing keys, recovery and device trust. Preserve SDK send guard. |
| People | Joined member list inside room details, IDs and raw power only. Account name missing. No profile or search. | 9. Collapsible searchable member list, profiles, roles and guarded moderation, account controls. |
| Access | Login detects flows and validates HTTPS but lacks field labels and clear stages. Settings is a single column. Forget and logout have no confirmation. | 10. Branded sign-in, validation, settings categories and confirmations. |
| Accessibility and cost | Tab and Escape only. Many small labels. Watch reprojects up to 500 events per change, draws 60 and formats every date each view. All rooms rebuilt each poll. No direct network or file access found in view. Keyring work already uses a blocking worker. | 11. Keyboard paths, small-window checks, measured rendering, bounded work, tests, screenshots, documentation. |

Keep Rust, Iced, tiny-skia, Tokio, and the SDK. Keep the single sync loop,
stale-session fences, HTTPS discovery, credential handling and explicit public
receipts. Use conventional commits on a topic branch for review. For each stage
review the diff, format, check the workspace, check formatting, then run locked
check, tests and Clippy with warnings denied. Use loopback fixtures for tests
and native rendering. Record actual platform coverage and any gaps. Real
account verification follows the separate manual checklist.

## Implementation notes

The reviewed baseline window showed blue-grey channel buttons, monospace
headings, repeated event cards and low-contrast inputs. The native palette now
follows Iced system appearance, with a dark fallback. The desktop uses
Helvetica Neue on macOS, Segoe UI on Windows and system sans on Linux. Text
contrast is covered by a unit test for both palettes.

The shell collapses to one pane beside the rail below 780 logical pixels.
Members replace the center below 1040 pixels. Space and room badges use the
SDK unread and mention counters. Original line icons are part of Russy under
the repository license. They use tiny-skia, already the Iced renderer.

The conversation uses a bottom-anchored scroll view with 60 rendered events
and up to 500 projected messages. Arrival while reading preserves the old page.
The SDK read marker splits groups, as do replies, local date changes and
five-minute gaps. A selectable read-only body passes wheel input to the parent.
Search returns the newest 60 matching loaded events. A reply or result opens
a page ending at the referenced message.

Hover and selection overlay the message tools. Right-click opens labeled
actions. Membership capabilities gate reply, reaction and redaction. Removal
requires confirmation. The editor supports Enter to send, Shift+Enter to
insert a newline and configurable Enter behavior. Drafts and edit backups are
in-memory and scoped to room and session. Completion tracks the originating
room even after navigation.

Media uses SDK thumbnails for plain images and SDK decryption for encrypted
sources. Workers cap input for decoding at 20 MiB and decoder allocation at
64 MiB. Up to 20 previews are retained on a page. A viewer loads the original
and fits it within 2560 pixels. SDK HTTP responses are still buffered before
the byte check. arboard supplies pasted images when the native clipboard has
no text. Pasted, picked and dropped files need a separate Upload action.

Security uses the strict Matrix SDK shield code and independent decryption
metadata. Retry asks the SDK to try the selected Megolm session again using
available keys. Recovery remains explicit. The device list uses the server's
sessions and locally known SDK trust. Outbound SAS is restricted to the
account's other devices. Only an explicit comparison can confirm a match.
Remote sign-out reports failure if the server requests additional authentication.

Account display names and images come from the signed-in profile. Search covers
joined and invited members before bounding the rendered list at 200. Role
labels summarize power-level and moderation permissions. Profiles expose the
actual power level and Matrix ID. Kick and ban still recheck permissions at
execution. Connection state describes local sync only.

Authentication labels the discovery, resolved-host, password and SSO steps
and adds confirmation before forgetting local credentials. The ten settings
categories expose working controls and read-only details. Preferences use the
platform configuration directory and are written asynchronously. They exclude
identifiers, credentials, drafts and message bodies.

Keyboard focus uses an Iced widget adapter. Tab and Shift+Tab include enabled
buttons. Space and Enter activate focused controls. Modal backgrounds block
input and focus traversal. Command or Ctrl with K opens room search, F opens
message search and comma opens settings. Alt+Up and Alt+Down step through
messages. Screen reader coverage still requires platform testing.

Timeline observation now uses the SDK subscription snapshot and ordered diffs,
coalescing up to 16 ready batches without a timer. The view builds tools for
hovered or selected events and uses native paragraphs for visible glyphs. The
first screenshot pass caught missing glyphs in some editor-only message rows.
System time zone discovery runs on a worker. A separate capture example opens
a real Iced window with a loopback SDK client for visual regression checks.

The follow-up room workflow pass separates directory lookup, joining and
creation. Each visit discards late search results. Room settings give invites
and topic edits separate inputs. Session, conversation, membership, directory
and security events have dedicated handlers. Cached capabilities refresh on
successful sync. Regression tests exercise a send completing after a room
switch, changes to zoom, keyboard selection and modal isolation.

The avatar queue now prioritizes the current page and filtered results, caps
the cache at 192 entries and permits four in-flight requests per session.
Changing pages drops unused preview tasks. Closing the viewer drops its load.
Loopback tests check avatar thumbnail reuse and SDK decryption of a PNG from
a cold media cache. Opening the full encrypted image reuses the SDK response.
One pending or failed attachment stays tied to its original room until sent,
discarded or signed out. Other rooms can show progress and navigate back.

The native keyboard scene filters and opens an SDK room, selects a message,
opens and dismisses its menu and prepares a reply. Shift+F10 or the Menu key
opens actions for the selection. A room-details capture exposed an omitted
Matrix summary being displayed as zero joined. Details now use a labeled
loaded count when available and otherwise omit the missing number.
