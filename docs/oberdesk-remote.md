# Oberdesk Remote product contract

## Product role

`Oberdesk Remote` is one bidirectional remote-access application for Windows.
There is no separate QuickSupport build.

The `oberdesk` Cargo feature produces the Oberdesk application. Builds without
this feature retain the upstream RustDesk behavior.

The supported Windows build command is:

```powershell
python3 build.py --portable --flutter --skip-portable-pack --hwcodec --vram --oberdesk
```

The `--oberdesk` build option must add the `oberdesk` Cargo feature. Omitting
the option must not add that feature.

## Build contract

An Oberdesk build must:

- use `Oberdesk Remote` as its application name;
- use `91.189.84.11` as its rendezvous server;
- validate that server with
  `gXVYC9jCgYeX4nbRlw31WueEBBnYyYfXMMGMsGcTb7E=`;
- support both incoming and outgoing connections;
- keep incoming connections available without an Oberdesk account;
- require an authenticated Oberdesk account before starting an outgoing
  connection.

Hiding an outgoing control is not an authorization boundary. The Oberdesk
backend and modified RustDesk infrastructure must reject an outgoing connection
without a valid, single-use connection permit.

## Billing contract

Incoming connections are always free and do not require authentication.

For each authenticated account, outgoing connections are billed as follows:

- the first three successful outgoing connections in each Moscow-time calendar
  month are free;
- each subsequent successful outgoing connection costs 10 RUB;
- no more than 400 RUB may be charged for connections in one calendar month;
- after connection charges reach 400 RUB, further outgoing connections are free
  until the end of that calendar month;
- an active 299 RUB monthly subscription makes all outgoing connections free
  during its subscription period;
- the minimum balance top-up is 100 RUB.

An outgoing connection is successful when the remote peer has accepted or
authenticated it and the remote session reaches the connected state. A failed,
cancelled or rejected attempt is not counted.

Reconnecting the same authenticated account to the same remote peer within ten
minutes after disconnection continues the previous connection and is not
counted or charged again.

Balance is charged to the account that starts the outgoing connection. If no
free connection, subscription or monthly cap applies, the backend must refuse
to issue a connection permit when the balance is below 10 RUB.

