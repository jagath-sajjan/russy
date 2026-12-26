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
before starting long polling. Only one sync request chain runs per session.
After successful polls, Russy pauses for 250 ms to bound the request rate.
Restored send queues resume after a successful sync. The SDK can then send
queued events even when their rooms are closed.
Transient errors preserve the last room list and delay retries up to 64 seconds.
Unknown tokens stop the loop. The SDK manages event identity, local echoes,
send queue storage and encrypted-room processing. Each active timeline update
projects up to 500 messages. The desktop lays out at most 60 at a time.
History beyond this window and full-text indexing are outside this alpha.

No Russy service is involved. Room membership, invitations and Space links are
Matrix state. See [security notes](../../SECURITY.md) before testing.
