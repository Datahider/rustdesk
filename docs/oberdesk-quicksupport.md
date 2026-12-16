# Oberdesk QuickSupport contract

## Product role

`Oberdesk QuickSupport` is the portable Windows application that a support
customer runs to receive remote assistance. It is not an operator console.
It does not require an Oberdesk, Telegram or MAX account.

## Build contract

The `oberdesk-quicksupport` Cargo feature produces the customer application.
Builds without this feature retain the upstream RustDesk behavior.

## Runtime contract

An Oberdesk QuickSupport build must:

- use `Oberdesk QuickSupport` as its application name;
- use `91.189.84.11` as its rendezvous server;
- validate that server with
  `gXVYC9jCgYeX4nbRlw31WueEBBnYyYfXMMGMsGcTb7E=`;
- operate in incoming-only mode;
- prevent outgoing remote-desktop, file-transfer, camera, terminal, RDP and
  port-forward connections, including command-line attempts;
- hide account, address-book and settings interfaces;
- run as a portable application and refuse installation;
- continue to show the local ID, temporary password, service status and
  incoming-connection confirmation UI.

## Security boundary

Incoming-only behavior is enforced by the Rust connection path. Hiding the
outgoing controls is not sufficient by itself. A rejected outgoing attempt
must fail before authenticating to the remote peer.

