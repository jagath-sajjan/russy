# Architecture Decisions 

this doc records significant technical decisions made during the dev of russy.

## ADR 001: rust are primary language

status: accepted 
rust provied mem safety, native performance & cross platform support.

## ADR 002: matrix as the comms protocol

status: accepted
matrix provides open federated comms protocoal & interoperability with existing clients.

## ADR 003: official matrix rust dDK

status: accepted
russy will use the official Matrix Rust SDK
instead of independently implementing the protocol.

## ADR 004: cargo workspace architecture

status: accepted
application logic protocol integration &
the desktop application are separated into
independent workspace packages.

## ADR 005: desktop first development

status: accepted
init development targets desktop platforms.
mobile & web clients may be considered after
the application core becomes sufficiently mature.

## ADR 006 — Desktop runtime

Use Iced 0.14 with Tokio and tiny-skia. This avoids requiring a particular
GPU API. Keyboard event subscriptions handle focus and cancellation. Native
file selection stays in the desktop application. OS secrets go through keyring
in blocking workers. Never print the contents of a desktop message.

## ADR 007 — Matrix integration

Use the same 0.21 SDK and SDK UI releases. Classic sync works independently of a
sliding sync deployment. SDK UI owns timeline updates, edits and local echoes.
No custom encryption, dedicated backend or parallel plaintext message store.
Use the local encrypted store even when online. Do not retry an encrypted send
as plaintext. Only the SDK decides which events to encrypt under Matrix rules.

## ADR 008 — Desktop rendering

Enable Iced's wgpu renderer by default. On machines without an available
adapter Iced can fall back to tiny-skia. Keep both renderers on the same
widget tree and the same color tokens. Set `ICED_BACKEND=tiny-skia` to
diagnose driver issues or build desktop with `--no-default-features` for a
software-only binary. The application has no frame-rate subscription for
idle chat. The test fixture subscribes only during a timing run.
