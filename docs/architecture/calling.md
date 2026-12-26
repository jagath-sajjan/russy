# Calling assessment for the desktop alpha

No voice, camera or screen sharing controls ship in this build.

[Element Call deployment guidance](https://github.com/element-hq/element-call/blob/main/docs/self_hosting.md)
describes a LiveKit selective forwarding unit (SFU) and a MatrixRTC authorization
service. The [Element Call repository](https://github.com/element-hq/element-call)
documents its embedded widget and transport discovery. A working Matrix chat
account does not establish that a server advertises a compatible transport.

## Proposed integration

1. Discover compatible transports through the homeserver. Check room membership
   and permissions. Surface missing infrastructure without joining a call.
2. Prototype a pinned Element Call widget in an isolated, origin-restricted
   webview. Bridge only required room-scoped widget capabilities with the SDK.
   Keep Matrix access tokens in the host. Review widget licensing before bundling.
3. Require explicit OS microphone, camera and screen capture consent. Exercise
   device selection, mute, reconnect, session cleanup and media encryption
   against an independent Element client. Fail closed when encryption cannot
   be negotiated. Never implement a custom fallback.
4. Validate a self-hosted authorization service and SFU with TLS and NAT traversal,
   including TURN-only networking. Measure join latency, CPU and packet loss.
   Test leaving, sleep, revocation, permission denial and a second device.

The Iced application currently lacks a webview host, media pipeline and permission
bridge. A native alternative would require a compatible MatrixRTC session stack
and LiveKit client with interoperable key handling on all three targets. Neither
path has been runtime tested. No Russy-operated service is required or planned.
