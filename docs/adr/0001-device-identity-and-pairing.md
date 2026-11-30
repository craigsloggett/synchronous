---
status: proposed
supersedes:
superseded_by:
---

# ADR-0001: Device Identity and Pairing

## Context

The [brief](../brief.md) rules out accounts and relays, and requires pairing
without typing anything technical. The rest of the system trusts the device
identities this decision establishes.

## Decision

- Each device generates its own identity keypair on first launch. The device ID
  is derived from the public key. [ADR-0003](0003-crypto-suite.md) picks the
  algorithms.
- Pairing starts from a one-time pairing code that one device shows and the
  other enters. A QR code, a short word code, or pasted text carries it, so a
  phone can scan a laptop, two laptops can exchange words, and two CLIs can
  exchange text for testing.
- The two devices run a PAKE keyed by the pairing code over the local network.
  Inside the channel it authenticates, they exchange identity public keys,
  protocol versions, and algorithm tags ([ADR-0004](0004-crypto-agility.md)).
- Each device pins the other's public key. Later sessions accept only pinned
  keys.
- A pairing code works once and expires after a short time. A failed attempt
  burns it.
- Trust is explicit and per device, so pairing A with B does not make A trust
  B's other peers.

## Alternatives Rejected

- Accounts or a login server: breaks the no-accounts hard line.
- Typed device IDs (Syncthing style): the user must never see an ID.
- QR-only pairing: laptops can't scan each other, and it would force an Android
  app before the engine can be tested.
- Using the pairing code directly as a key: anyone who records the exchange can
  brute-force a short code offline. A PAKE limits an attacker to one live guess
  per code.

## Consequences

- If every paired device is lost, recovery is impossible.
- Revoking a lost device needs its own flow, and that flow isn't designed yet.
- Both devices must be on the same network to pair.
- Word codes can stay short, because each guess needs a live attempt that burns
  the code.
- Because the PAKE is classical, a quantum attacker would have to be active
  during the pairing window. A recorded pairing reveals only public keys.
- The CLI must support the pasted-text carrier, so pairing can be tested between
  two CLI peers and in simulation.

## Open Questions

- Key storage per platform (Android Keystore, macOS Keychain, file for CLI).
- How long a pairing code stays valid.
