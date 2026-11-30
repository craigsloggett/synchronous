---
status: accepted
supersedes:
superseded_by:
---

# ADR-0002: Local Peer Discovery

## Context

Paired devices ([ADR-0001](0001-device-identity-and-pairing.md)) need to find
each other. IPs change and devices move between networks. Relays and third-party
servers are ruled out by the [brief](../brief.md).

## Decision

- Discovery uses mDNS on the local network, without a server. Each device
  announces itself and listens for its peers.
- Peers connect directly over an authenticated, encrypted channel using the keys
  from ADR-0001 and the suite in [ADR-0003](0003-crypto-suite.md).
- In v1, sync happens only when devices share a local network.

## Alternatives Rejected

- Relays: ruled out by the brief's hard lines.
- Self-hosted rendezvous server: too much for the target user.
- NAT hole punching: needs a coordination server and is out of scope for v1.

## Consequences

- Announcements are visible to anyone on the LAN, so they should not reveal a
  stable device ID.
- Networks that block multicast (guest Wi-Fi, some corporate networks) won't
  sync in v1.
- Android background networking and multicast limits must be checked before
  work starts on the Android shell.

## Open Questions

- Announcement format that doesn't leak a stable identifier.

This ADR leaves message formats to `docs/protocol/`.
