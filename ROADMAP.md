# Russy Roadmap

This document outlines the planned development milestones.

The roadmap is subject to change as the project evolves.

## M0 — Project Foundation

- [x] Est project identity.
- [x] Create public repository.
- [x] Init Rust workspace.
- [x] Est component architecture.
- [x] Add Matrix Rust SDK.
- [x] Verify local compilation.
- [x] Est project documentation.
- [x] Config continuous integration.
- [ ] Verify cross platform CI.

## M1 — Homeserver Connectivity

- [ ] Construct Matrix client.
- [ ] Validate homeserver URLs.
- [ ] Implement homeserver discovery.
- [ ] Retrieve server capabilities.
- [ ] Handle connection errors.
- [ ] Est connectivity tests.

## M2 — Authentication

- [ ] Implement password auth.
- [ ] Investigate delegated auth.
- [ ] Implement secure session storage.
- [ ] Implement session restoration.
- [ ] Implement logout.

## M3 — Room Synchronization

- [ ] Synchronize account state.
- [ ] Retrieve joined rooms.
- [ ] Retrieve room metadata.
- [ ] Track membership changes.
- [ ] Handle synchronization failures.

## M4 — Messaging

- [ ] Send text messages.
- [ ] Receive text messages.
- [ ] Implement message timelines.
- [ ] Implement replies.
- [ ] Implement reactions.
- [ ] Implement attachments.
- [ ] Implement message editing.

## M5 — Secure Messaging

- [ ] Integrate end-to-end encryption.
- [ ] Implement device verification.
- [ ] Implement cross signing.
- [ ] Implement key backup and recovery.
- [ ] Validate encrypted room interoperability.

## M6 — Native Desktop Interface

- [ ] Select GUI framework.
- [ ] Implement login interface.
- [ ] Implement community sidebar.
- [ ] Implement channel sidebar.
- [ ] Implement message timeline.
- [ ] Implement message composer.
- [ ] Implement member list.
- [ ] Implement themes and accessibility.

## M7 — Community Management

- [ ] Implement Matrix Spaces.
- [ ] Implement nested Spaces.
- [ ] Implement room creation.
- [ ] Implement invitations.
- [ ] Implement permissions.
- [ ] Implement moderation tools.
- [ ] Implement community discovery.

## M8 — Voice and Video

- [ ] Investigate MatrixRTC integration.
- [ ] Implement voice communication.
- [ ] Implement video communication.
- [ ] Implement screen sharing.
- [ ] Implement audio device management.
- [ ] Implement push-to-talk.

## M9 — Public Alpha

- [ ] Cross platform release builds.
- [ ] Security review.
- [ ] Performance benchmarks.
- [ ] Accessibility testing.
- [ ] Interoperability testing.
- [ ] User documentation.
- [ ] Release public alpha.

## Long-Term Objectives

- Offline first functionality.
- Low bandwidth operation.
- Local message search.
- Extensibility.
- Multiple account support.
- Mobile platform support.
- Sustainable community governance.
