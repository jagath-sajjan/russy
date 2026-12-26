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

Target platforms:

- Linux
- macOS
- Windows

Platform support remains experimental until
validated through continuous integration and
release testing.

## Alpha environment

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
