# <img src="docs/screenshots/macos-icon.png" alt="" width="44"> Russy

Russy is a native desktop Matrix client for community chat, built with Rust
2024, Iced, Tokio and the official Matrix Rust SDK. Bring your own homeserver.
There is no Russy account, backend or mandatory telemetry.

**Russy 1.0.0** is the first desktop release. Use a test account while
real-world interoperability checks are ongoing. Russy has not undergone
an independent security audit.

[Download v1.0.0](https://github.com/jagath-sajjan/russy/releases/tag/v1.0.0) ·
[Screenshots](#screenshots) · [What's new](CHANGELOG.md) · [Roadmap](ROADMAP.md)

[![Russy in dark mode with Spaces, channels, a conversation, an inline image and room members](docs/screenshots/conversation.png)](docs/screenshots/conversation.png)

## Screenshots

These screenshots show the current `main` build on macOS with a temporary
Matrix test account. Select an image to see it at full size.

| Light theme | Message actions |
| --- | --- |
| [![A conversation with an unread marker and an inline image in light mode](docs/screenshots/light.png)](docs/screenshots/light.png) | [![Reply, react, edit and copy controls on a selected message](docs/screenshots/actions.png)](docs/screenshots/actions.png) |

| Compact replies | Emoji and skin tones | Offline GIFs |
| --- | --- | --- |
| [![A narrow window with the original message above the reply field](docs/screenshots/reply.png)](docs/screenshots/reply.png) | [![Emoji picker with a skin tone selected and a hover hint below the grid](docs/screenshots/emoji-hover.png)](docs/screenshots/emoji-hover.png) | [![Searchable gallery of original Russy GIFs](docs/screenshots/gifs.png)](docs/screenshots/gifs.png) |

| Sign-in · Light | Sign-in · Dark |
| --- | --- |
| [![Russy homeserver prompt against a sunlit meadow](docs/screenshots/login-light.png)](docs/screenshots/login-light.png) | [![Russy homeserver prompt under a moonlit sky](docs/screenshots/login.png)](docs/screenshots/login.png) |

[Encryption warnings](docs/screenshots/trust.png) ·
[Key recovery](docs/screenshots/recovery.png) · [Before and after](docs/development/desktop-review.md)

## Install

**Download Russy 1.0.0** for
[macOS Apple Silicon](https://github.com/jagath-sajjan/russy/releases/download/v1.0.0/Russy-1.0.0-darwin-arm64.zip),
[Windows x64](https://github.com/jagath-sajjan/russy/releases/download/v1.0.0/Russy-1.0.0-windows-AMD64.zip) or
[Linux x86-64](https://github.com/jagath-sajjan/russy/releases/download/v1.0.0/Russy-1.0.0-linux-x86_64.tar.gz).
Check the archive against [SHA256SUMS](https://github.com/jagath-sajjan/russy/releases/download/v1.0.0/SHA256SUMS) before extracting.
For a local build, use a recent stable Rust toolchain. See the
[platform prerequisites](docs/development/setup.md) and [security notes](SECURITY.md).

    cargo run --locked -p desktop
    cargo build --release --locked -p desktop
    python3 scripts/package.py

Packaging needs Python 3.11 or newer. The archive appears in target/dist.
When downloading CI artifacts directly from a workflow, extract the outer
artifact zip first. Release downloads already contain the native archive.

- **macOS** — Extract the release zip, move Russy.app to Applications and launch
  it. Local signing is ad hoc. Distributed builds are not notarized. Build
  from source if macOS blocks the downloaded bundle.
- **Linux** — Extract the tarball to a new folder. Run ./bin/russy or install
  bin/russy under ~/.local/bin. Copy both share/applications and share/icons
  to their matching directories under ~/.local/share to install the launcher
  and its icon. Include ~/.local/bin on PATH.
- **Windows** — Extract the release zip and run Russy.exe. The executable has no
  publisher signature. You can build with Cargo using the MSVC toolchain.

## Chat

1. Enter the server name from your Matrix ID or a full HTTPS homeserver URL.
   Check the resolved host before choosing browser sign-in or a password.
   Unlock the OS credential store when prompted. Restarting restores one
   device. Avoid running multiple copies against the same profile.
2. Choose Home, Direct messages or a Space on the rail. Use **+** to browse
   the directory, join by address or create a private room or Space. Creation
   inside a Space links the new child when permitted. **New rooms are
   unencrypted.** Check the room header before sending.
3. Hover, select or right-click a message for actions. Select a reply preview
   to return to its original message when loaded. Editing temporarily sets
   aside the current draft. Return to a room to resume its draft.
4. Choose a file, drop one into chat or paste an image on supported systems.
   Confirm **Upload** to send the attachment separately. Select an image to
   inspect it or use **Save as** to write a decrypted file to a new path.
5. The header opens members, room settings and the **Mark read** action.
   Marking read sends a public receipt. Typing indicators and automatic image
   previews can be turned off in **Privacy and security**.
6. Open the account menu or settings to inspect your full Matrix ID, devices
   and backup. Verify your backup before signing out. Closing the window
   retains your session. Cached history can appear before sync completes.
   Queued messages can be sent after reconnecting or restarting.

### Emoji and reactions

Open the smile button in the composer or choose **Add reaction** on a
message. Browse the categories, search across them or paste an emoji into
search. Enter picks the first result on the current page. The hand menu
changes the preferred skin tone. Quick picks include your recent choices
until sign-out or exit. Reaction counts are interactive. Select a badge to
add your reaction or remove your own when your permissions allow it.

Type a shortcode such as `:wave:` after a space or at the start of a line.
Use Up and Down to browse suggestions, Tab or Enter to insert and Escape
to dismiss. Pasted drafts keep their literal text. Glyphs depend on your
system emoji font. See [catalog credits](docs/licenses/README.md).

### Animated GIFs

Open **GIF** in the composer to search 12 original Russy reactions offline.
Hover to play one, or use Tab and Enter. Selecting a GIF stages a preview
above the draft. Click the preview to pause or play it. Choose **Upload**
to send the GIF separately or **×** to discard it. You can also drop a GIF
in chat or use the attachment button.

**My GIFs → Add** saves up to 128 shortcuts to files you select. Their
paths are stored in a local, unencrypted list in your OS profile, shared
across Russy logins on that profile. Removing a shortcut keeps the file.
If you move a GIF, add it again. Files can be up to 20 MiB.

Use **Play GIF** in the attachment row to play it in place or select the
image to open the viewer. Only one chat animation plays at a time.
**Accessibility → Reduce motion** disables hover playback and starts
the viewer and staged preview paused. **Privacy and security** controls
automatic image previews.
Oversized animations can still be saved with **Save as**.

### Online GIF search

**GIF → KLIPY** is optional. Type a query and press Enter. KLIPY receives
the search and your IP address. Choose a result to preview it and **Send link**
to share the original URL in the room. A recipient can click **Play from KLIPY**
to contact the provider and play it inline. Other Matrix clients receive a
regular link. Local GIFs and encrypted Matrix attachments work independently.

To configure [KLIPY](https://docs.klipy.com/gifs-api/gif-items-api), set
`RUSSY-CROSS` at runtime or put `RUSSY-CROSS=your-key` in a private `.env`
file. A source checkout reads the repository root. Packaged builds can read
the file next to Russy.app or the executable. If a key is missing, choose
a file from the picker for this session. The release contains no key.

### Keyboard

Use Command on macOS and Ctrl on Windows and Linux.

| Keys | Action |
| --- | --- |
| Ctrl / Command + K, then Enter | Find a room in this section and open the first match |
| Ctrl / Command + F | Search loaded messages by text or sender |
| Ctrl / Command + E | Open the emoji picker in chat |
| Ctrl / Command + G | Choose a GIF when attachments are available |
| Alt + Up / Down | Select the previous or next message |
| Shift + F10 or Menu | Open actions for the selected message |
| Ctrl / Command + End | Jump to the latest messages |
| Enter | Send by default, configurable in Advanced |
| Shift + Enter | Add a line |
| Ctrl / Command + Enter | Send with either Enter preference |
| Escape | Close the current overlay or cancel a reply or edit |
| Tab / Shift + Tab | Move between controls |
| Space or Enter | Activate a focused button |
| Ctrl / Command + comma | Open settings |

## Limits

- The desktop supports password and Matrix SSO where advertised. OAuth-only
  login, QR and incoming verification requests, calls, advanced role editing
  and multiple active accounts remain outside version 1.0. Russy can initiate
  a short authentication string (SAS) comparison with another known device
  on your account. Some servers require another client for remote sign-out.
- Only joined or invited Space children appear. The conversation projects
  the latest 500 messages and lays out at most 60. Search includes the loaded
  window. The member list shows up to 200 matches. There is no presence
  estimate or pinned-message browser.
- Desktop preferences persist on this machine. Drafts stay in memory until
  sign-out or exit. One attachment up to 20 MiB can be pending at a time.
  Preview support covers PNG, JPEG, WebP and GIF. SDK downloads buffer in memory.
- See [verification and remaining coverage](docs/development/desktop-review.md)
  before using the client with a real account.

## Project

[Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md) · [Architecture](docs/architecture/overview.md) ·
[Decisions](docs/architecture/decisions.md) · [Log](docs/development/development-log.md) ·
[Contributing](CONTRIBUTING.md) · [Calling research](docs/architecture/calling.md)

Independent open-source project, licensed under [GPL-3.0-only](LICENSE).
