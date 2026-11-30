# Project Brief

## Project

Synchronous keeps a person's files in sync across their own devices. Like
Syncthing, it sends files directly from one device to another without a server
in the path. Unlike Syncthing, it's built for non-technical users and hides
every networking and cryptography detail behind a pairing step that anyone can
finish.

## Audience

The app is for a non-technical person with a phone and a laptop who wants the
same files on both. They don't know what a port is. They may have tried
Syncthing and given up during setup.

If a decision makes the app better for a power user but harder for this person,
it's the wrong decision.

## Goal

The user should be able to say:

- "My photos just show up on my laptop."
- "I didn't have to set anything up after the first time."
- "Nobody else can see my stuff."

## Hidden from the User

- Device IDs, keys, and fingerprints
- Ports, IP addresses, and network settings
- Folder paths the user didn't choose
- Conflict files with machine-generated names
- Error messages that need a technical action to fix

## Hard Lines

- No relays
- No accounts
- No cloud or third-party server in the data path
- End-to-end encryption, so only the user's paired devices can read their files
- Open source

## Non-Goals

The first version leaves out:

- Replacing Syncthing for power users
- Sharing files with other people
- Windows support
- Sync outside a shared local network
  ([ADR-0002](adr/0002-local-peer-discovery.md))
- Recovery after every paired device is lost
  ([ADR-0001](adr/0001-device-identity-and-pairing.md))

## Success Criteria

- A first-time user pairs two devices without help in under five minutes.
- A photo taken on the phone appears on the laptop within a minute of both
  devices joining the same local network, with no action from the user.

## Open Questions

- Which folders sync by default on Android?
- What does the user see when a conflict happens, if anything?
