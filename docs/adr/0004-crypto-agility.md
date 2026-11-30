---
status: accepted
supersedes:
superseded_by:
---

# ADR-0004: Crypto Agility

## Context

Algorithms get broken or deprecated. The goal is to swap whatever breaks without
forcing every device to re-pair. This policy lives apart from
[ADR-0003](0003-crypto-suite.md) because the suite may be superseded while the
policy should outlive it.

## Decision

- Every handshake carries a protocol version.
- Each protocol version fixes one suite, and peers don't negotiate individual
  algorithms.
- Keys and identities are tagged with the algorithm that created them, so keys
  from old and new algorithms can coexist during a migration.
- A device can rotate its keys without re-pairing by signing the new key with
  the old one.
- Each release defines a minimum protocol version. Peers refuse any lower
  version and never fall back silently.

## Alternatives Rejected

- Algorithm negotiation menus: invite downgrade attacks.
- No versioning: a suite change would mean re-pairing every device.

## Consequences

- [ADR-0001](0001-device-identity-and-pairing.md) and
  [ADR-0002](0002-local-peer-discovery.md) must carry version and algorithm
  tags.
- Raising the minimum version strands devices that haven't updated. The
  user-facing message must fit the [brief](../brief.md).
- Accepting an unknown or lower version is a bug. A simulation test must
  attempt a downgrade to catch it.

## Open Questions

- Key rotation when a peer is offline.
