# Development Setup

## Requirements

- rust stable
- cargo
- git
- platform specific build dependencies

## Clone

    git clone https://github.com/jagath-sajjan/russy.git
    cd russy

## Development Components

    rustup component add rustfmt clippy

## Compilation

    cargo check --workspace

## Testing

    cargo test --workspace

## Formatting

    cargo fmt --all

## Linting

    cargo clippy --workspace --all-targets -- -D warnings

## Running

    cargo run -p desktop

## Supported Platforms

CI builds and packages Russy on Linux, macOS and Windows. Native
window captures in this repository were taken on macOS. The manual
checklist covers account, input and device behavior that a build runner
cannot establish.

## Desktop environment

Use Rust stable 1.96 or newer and a platform C/C++ toolchain with CMake.
On macOS install Xcode Command Line Tools. On Windows use MSVC Build Tools.
On Debian or Ubuntu install build-essential, pkg-config, cmake, libdbus-1-dev,
libxkbcommon-dev and libwayland-dev. Linux desktops need a Secret Service
provider, a working session bus and a file chooser portal. macOS uses Keychain
and Windows uses Credential Manager.

Run the locked checks from CONTRIBUTING.md. Unit and mock tests need loopback
sockets. The public discovery smoke test is optional and unauthenticated.

    cargo test --locked -p matrix-service public_discovery -- --ignored --nocapture
    cargo run --locked -p desktop

### Application icons

`apps/desktop/src/brand.rs` defines the Russy mark, its proportions and the
dark rail colors. The launcher and the navigation rail use the same path.
After a change, regenerate the assets from the repository root on macOS
with the native `iconutil` tool available.

    cargo run --locked -p desktop --example app_icons
    cargo run --locked -p desktop --example app_icons -- --check

Check in the resulting PNG, ICO and ICNS. Windows embeds the ICO at build
time. Linux uses the PNG for the window and installed desktop entry.
Packaged Mac apps use the ICNS in Contents/Resources. Direct launches use
the same data through AppKit. The example can also regenerate the PNG
and ICO on other operating systems.

## Manual acceptance

Use a dedicated test account and a second Matrix client. Keep credentials on
your machine. Check the resolved host and try a rejected login first. Verify
password and supported SSO separately. Restart and compare device IDs. Test
opening a Space, navigating a nested Space, accepting an invite and receiving
a message while another room is selected. Check for duplicate echoes after
a reconnect. Verify pagination, retry, reactions, replies, edits, redaction,
typing and public receipts from both clients. Save a small attachment to a
new test path and compare the bytes. Repeat in an encrypted room and verify
the other client reports encrypted events. Test recovery only on an account
with independently backed-up keys. Check a locked credential store, revoked
token, offline startup, local forget and online logout. Confirm a restart
after logout requires sign-in and inspect active devices in your other client.

## Paging microbenchmark

    cargo run --release --locked --target-dir target/paging -p client-core --example paging

On 2026-12-26, Apple M1 macOS with Rust 1.100.1, three consecutive runs
while desktop builds were running measured 10.248, 6.722 and 4.722 ms for
one million page-range calculations. Each checksum was 194040000. This only
exercises index arithmetic. It does not measure rendering, SDK latency, memory,
startup time or real-world chat throughput.

## Native desktop captures

Run the capture example in a graphical desktop session with loopback sockets
available. It opens the Iced application view with a temporary SDK account,
captures its own window and exits. It skips the credential vault. The test
server, sample conversations and image are confined to the example.

    cargo run --locked -p desktop --example capture

The default file is `target/capture.png`. Use a unique `SHOT` path for each
image. The example writes to the named file and overwrites an existing file.
On a POSIX shell, for example, run the following commands from the project root.

    MEMBERS=1 SHOT=target/members.png cargo run --locked -p desktop --example capture
    SMALL=1 SCENE=reply SHOT=target/reply.png cargo run --locked -p desktop --example capture
    LIGHT=1 SCENE=access SHOT=target/access.png cargo run --locked -p desktop --example capture
    SCENE=keyboard SHOT=target/keyboard.png cargo run --locked -p desktop --example capture
    SCENE=emoji SHOT=target/emoji.png cargo run --locked -p desktop --example capture
    LIGHT=1 SMALL=1 SCENE=emoji-search SHOT=target/hearts.png cargo run --locked -p desktop --example capture

Use `emoji-people`, `emoji-tones`, `emoji-insert` and `emoji-suggest` to
check category paging, skin tone, insertion and completion. Set `TINY=1`
to exercise the logical space of a minimum window at 130 percent scale.

Use `pack`, `pack-two`, `pack-search`, `pack-preview`, `pack-picked`,
`pack-paused` and `pack-mine` to test the local GIF picker. The last
scene substitutes project assets and a missing file for any personal
bookmarks. The 12 bundled loops are generated entirely from the scenes
in `apps/desktop/examples/gif_pack/`. To regenerate the tracked assets run

    cargo run --locked -p desktop --example gif_pack

The `gif-play`, `gif-pause`, `gif-viewer`, `gif-reduced` and `gif-poster`
scenes compare two captures 390 ms apart using an animated loopback
attachment. Leave the window focused. The first and third scenes expect
movement. The others expect a stable preview.

In PowerShell set environment variables with `$env:SCENE = "keyboard"` and
remove them after the run with `Remove-Item Env:SCENE`. The flags `LIGHT`,
`SMALL`, `MEMBERS` and `LOGIN` use presence, so unset the flag to turn it off.
Other scenes include `empty`, `first`, `rooms`, `explore`, `create`, `details`,
`long`, `stress`, `actions`, `context`, `edit`, `emoji`, `viewer`, `warning`,
`settings` and `security`. The keyboard scene should report a successful room
switch and show an unsent reply. Verify that media finished loading before
using a capture. Actual fonts, scale, local dates and timing vary by machine.

For a live acceptance pass, initiate verification with another device on the
same test account. Check both the rejection and matching paths. Confirm
trust from the other client. Check accessible navigation and text selection
with the native keyboard and assistive tools on each platform. Repeat
the [visual review](desktop-review.md) after changes to layout and rendering.

## Redraw measurements

Run in a graphical session without another build competing for CPU time.
Only the example has the timing driver. It uses a 500-event room, scrolls
away from the bottom and reports whether the jump control preserved that
position. Then it steps through scrolling, typing and movement between
message actions. No text is sent. Increase `PERF_ROOMS` for a large sidebar.

    cargo build --locked --release -p desktop --example capture
    PERF_FRAMES=48 target/release/examples/capture
    PERF_ROOMS=1500 PERF_FRAMES=48 target/release/examples/capture
    ICED_BACKEND=tiny-skia PERF_FRAMES=48 target/release/examples/capture

Use the following replay to exercise large scroll jumps, filtering and
incremental room list changes, then inspect the sidebar around row 1,080.

    SCENE=scroll-rooms PERF_ROOMS=1500 SHOT=target/rooms.png target/release/examples/capture

Compare median and 95th percentile intervals at the same window size,
display scale, refresh rate and power setting. A redraw interval includes
display pacing. It measures a different part of the application from the
time to construct a view. It cannot determine input latency or network speed.

To replay a hover, set `HOVER=x,y` in logical window coordinates. The
capture example moves an internal pointer only. Add `CLICK=1` to replay
a left-click after the hint appears. The following checks target the
composer and the narrow emoji picker.

    HOVER=1065,703 SHOT=target/hover.png cargo run --locked -p desktop --example capture
    SCENE=emoji-people SMALL=1 HOVER=260,332 CLICK=1 SHOT=target/selection.png cargo run --locked -p desktop --example capture

## Native release builds

CI checks the desktop redesign branch and main on all three native runners.
A stable version tag such as `v1.0.0` runs the same matrix. The publish job
requires all three packages, a matching workspace version and a matching
first changelog section. It checks the archive contents, writes SHA256SUMS
and creates a GitHub Release for the existing tag. Only the publish job
has write access. Service keys and local .env files stay out of archives.

The native scenes `online` and `online-missing` are offline. With an
authorized KLIPY key, use `SCENE=klipy-live` to check a fixed search.
An optional test checks the original link, poster and animation without
posting to any room.

    cargo test -p desktop --locked live_klipy -- --ignored
