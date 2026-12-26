# Russy

Russy is a native desktop Matrix client for community chat, built with Rust
2024, Iced, Tokio and the official Matrix Rust SDK. Bring your own homeserver.
There is no Russy account, backend or mandatory telemetry.

**0.1.0-alpha.1** is experimental. Use a test account. Russy has not been
security audited. No public release has been published by this build process.

## Install

Build locally with a recent stable Rust toolchain. See the
[platform prerequisites](docs/development/setup.md) and [security notes](SECURITY.md).

    cargo run --locked -p desktop
    cargo build --release --locked -p desktop
    python3 scripts/package.py

Packaging needs Python 3.11 or newer. The archive appears in target/dist.
GitHub Actions also builds archives on native runners. Download the artifact
for your OS and architecture from a successful run and extract the outer
artifact zip first. Only use builds from a trusted checkout or workflow.

- **macOS** — Extract the inner zip, move Russy.app to Applications and launch
  it. Local signing is ad hoc. Distributed builds are not notarized. Build
  from source if macOS blocks the downloaded bundle.
- **Linux** — Extract the tarball to a new folder. Run ./bin/russy or install
  bin/russy under ~/.local/bin and the desktop entry under
  ~/.local/share/applications. Include ~/.local/bin on PATH.
- **Windows** — Extract the inner zip and run Russy.exe. The executable has no
  publisher signature. You can build with Cargo using the MSVC toolchain.

## Chat

1. Enter a Matrix server name for discovery or its final HTTPS base URL.
   Confirm the resolved host before choosing browser SSO or a password.
2. Unlock the OS credential store if prompted. Restarting restores one device.
   Do not run multiple copies against the same profile.
3. Use **All**, **DM** or a Space in the left rail. Select a channel. Use
   **Join or create** for a room alias, a server directory search or a new
   private room or Space. Creating inside a selected Space links the child
   when permitted. New rooms are unencrypted. Check the header before sending.
4. Press Enter to send. Select a message for reply, +1 reaction, edit,
   removal, save or retry as applicable. Use File for uploads up to 20 MiB.
   Cached messages can appear before sync finishes. Queued messages may be
   sent automatically after reconnecting or restarting.
   Typing notifications are automatic. Mark read sends a public receipt.
5. Use Details to see membership and change the topic. Account Settings
   includes themes, device trust, backup and recovery, and sign-out.
   Verify your backup elsewhere before signing out. Closing the window
   keeps the session. Check active devices if server revocation fails.

## Limits

Password and Matrix SSO are supported where advertised. OAuth-only servers,
SAS/QR verification, calls, local full-text search, advanced role editing and
multi-account switching are unavailable. Only joined or invited Space children
are listed. The timeline projects the newest 500 messages and draws up to 60
per page. The member panel shows up to 200 members. Drafts and appearance
settings are temporary. Switching channels discards the current draft.
File downloads are buffered in RAM. SDK queue recovery, encryption, account
flows and transfers require real-client testing before relying on them.

## Project

[Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md) · [Architecture](docs/architecture/overview.md) ·
[Decisions](docs/architecture/decisions.md) · [Log](docs/development/development-log.md) ·
[Contributing](CONTRIBUTING.md) · [Calling research](docs/architecture/calling.md)

Independent open-source project, licensed under [GPL-3.0-only](LICENSE).
