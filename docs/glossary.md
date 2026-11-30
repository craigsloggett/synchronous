# Glossary

Changes to this file go through a spec PR. Implementation work must not edit it.
If you need a term that isn't here, stop and ask.

Each term has a definition and what it is not.

## Device

One install of the app on one machine, with its own identity keypair. A device
isn't a user, a person, or a machine. Reinstalling the app creates a new device.

## Identity

A device's long-term public key, from which its device ID is derived
([ADR-0001](adr/0001-device-identity-and-pairing.md)). An identity isn't an
account, a username, or anything the user sees.

## Pairing

The one-time act of two devices establishing mutual trust. They run a PAKE over
a pairing code, then pin each other's public keys
([ADR-0001](adr/0001-device-identity-and-pairing.md)). Pairing isn't discovery
or a session.

## Pairing Code

A short code that one device shows and the other enters to start
pairing. A QR code, a short word code, or pasted text carries it. A pairing code
isn't a key. It works once and expires after a short time, and a failed
attempt burns it.

## PAKE

Password-authenticated key exchange. Two devices that share a short pairing
code use it to agree on a strong key ([ADR-0003](adr/0003-crypto-suite.md)).
A PAKE doesn't reveal the code, and each failed guess needs a live attempt.

## Peer

A paired device, from the point of view of another device. Other devices on the
network, including unpaired devices seen via discovery, aren't peers.

## Folder

A directory the user chose to sync, shared between a set of peers. The same
folder can live at different paths on different devices, so a folder isn't a
path.

## File

A single synced item inside a folder, identified across devices by its path
relative to the folder root. A file isn't identified by its absolute path on
disk.

## Version

A specific state of a file's content and metadata, as known by one device. Wall
clocks across devices can't be trusted for ordering, so a version isn't a
timestamp.

## Change

A transition of a file from one version to another, made on one device.
A change isn't a sync event. It happens locally and is propagated later.

## Conflict

Two versions of the same file where neither descends from the other, because
each was changed on a different device without seeing the other's change. When
one version descends from the other, the older one is out of date and the newer
one replaces it.

## Discovery

How a device finds the network address of a peer it already trusts
([ADR-0002](adr/0002-local-peer-discovery.md)). Discovery isn't pairing or
authentication.

## Device ID

A short identifier derived from a device's public key
([ADR-0001](adr/0001-device-identity-and-pairing.md)). The engine uses it to
tell devices apart. A device ID isn't chosen, typed, or shown to the user.

## Session

A live, authenticated connection between two peers, established after discovery
and torn down when either side leaves the network. A session isn't pairing.
Pairing happens once, and a session happens every time peers reconnect.

## Protocol Version

A number carried in every handshake that fixes the wire format and the suite
both peers use ([ADR-0004](adr/0004-crypto-agility.md)). Peers don't negotiate
individual algorithms, and they refuse any version below the release minimum.

## Suite

The fixed set of cryptographic algorithms a protocol version uses for key
exchange and signatures ([ADR-0003](adr/0003-crypto-suite.md)). Each protocol
version has exactly one suite, so peers don't choose between algorithms.

## Open Questions

- Are renames tracked, or are they a delete plus a create?
- How are versions ordered without trusted clocks?
- What does deletion mean, and how long are tombstones kept?
