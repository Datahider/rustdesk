# Oberdesk Remote authentication contract

## Product boundary

`Oberdesk Remote` is one bidirectional application. Receiving an incoming
connection is free and does not require an Oberdesk account. Starting an
outgoing connection requires an Oberdesk account.

The `/remote` bot command is not part of the current product contract.

## Identity provider

Interactive sign-in is delegated to the existing `Key` bots through
`auth.ioannidis.ru`. The supported providers are Telegram and MAX.

The desktop application must not receive or store a Telegram or MAX bot token.
It starts authentication through the Oberdesk backend and opens the selected
provider flow in the user's browser. The Oberdesk backend exchanges the
resulting authorization code with `auth.ioannidis.ru` and returns an Oberdesk
session to the desktop application.

The identity returned by `Key` is the pair of provider and external user ID.
Telegram and MAX identities must not be linked automatically. Cross-provider
linking requires a separate, explicit authenticated procedure.

## Ownership

`Key` owns provider authentication only. Oberdesk owns:

- the Oberdesk account;
- balance and billing history;
- registered devices and their certificates;
- connection authorization and revocation.

No billing or remote-desktop state is stored in the `Key` bots.

## Security boundary

Successful messenger authentication does not by itself grant access to the
RustDesk infrastructure. The Oberdesk backend issues and revokes device
credentials and single-use outgoing-connection permits enforced by the
modified rendezvous and relay servers.
