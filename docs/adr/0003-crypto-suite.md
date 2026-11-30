---
status: proposed
supersedes:
superseded_by:
---

# ADR-0003: Crypto Suite

## Context

Crypto choices are hard to reverse and must not be made by an agent, so this ADR
names the protocols and algorithms. [ADR-0004](0004-crypto-agility.md) covers
how the suite gets replaced.

## Decision

- Sessions use TLS 1.3 through `rustls`, with `aws-lc-rs` as the crypto
  provider.
- Both peers authenticate with raw public keys (RFC 7250), without certificates
  or certificate authorities. Each peer accepts only the keys it pinned during
  pairing ([ADR-0001](0001-device-identity-and-pairing.md)).
- Key exchange uses the X25519MLKEM768 hybrid group (RFC 10024) and no other
  group. It stays secure if either X25519 or ML-KEM-768 holds.
- The only cipher suite is `TLS13_AES_256_GCM_SHA384`.
- Identity keys and signatures use Ed25519.
- Pairing uses CPace on ristretto255 as its PAKE.
- 0-RTT data and session resumption are turned off.
- Each protocol version fixes this whole suite, and peers don't negotiate any
  part of it.

## Alternatives Rejected

- Noise: lacks a standard hybrid post-quantum pattern, so the project would have
  to design its own.
- X.509 certificates: add parsing and expiry handling, and trust comes from
  pinning anyway.
- X25519 only: exposed to harvest-now, decrypt-later attacks.
- ML-KEM only: drops a well-understood algorithm for a newer one with less
  real-world scrutiny.
- SPAKE2 for pairing: the CFRG selected CPace as its recommended balanced PAKE.
- Per-connection algorithm negotiation: invites downgrade attacks.

## Consequences

- Handshakes grow by about 1 KB per ML-KEM key or ciphertext, and every
  reconnect runs a full handshake. Both costs are acceptable on a LAN.
- `aws-lc-rs` builds C code, so every platform build, Android included, needs a
  C toolchain.
- AES-256-GCM relies on hardware AES. Every target platform has it.
- The CPace implementation must be vetted before the first pairing slice.

## Open Questions

- Which CPace crate to depend on.
- Whether to add a post-quantum signature later.
