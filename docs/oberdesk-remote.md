# Oberdesk Remote product contract

## Product role

`Oberdesk Remote` is one bidirectional remote-access application for Windows.
There is no separate QuickSupport build.

The `oberdesk` Cargo feature produces the Oberdesk application. Builds without
this feature retain the upstream RustDesk behavior.

The supported Windows build command is:

```powershell
python3 build.py --portable --flutter --hwcodec --vram --oberdesk
```

The Windows CI build must install `unzip` before the Flutter action, then add
the Flutter SDK `bin` directory reported by the installer to `GITHUB_PATH`
before invoking Flutter.

The `--oberdesk` build option must add the `oberdesk` Cargo feature. Omitting
the option must not add that feature.

## Build contract

An Oberdesk build must:

- use `Oberdesk Remote` as its application name;
- use the Oberdesk mark and wordmark from `oberdesk.ru` instead of RustDesk
  application artwork;
- render the home screen's left pane in `#0b0e13`, with the Oberdesk mark in
  `#b9f227`, its wordmark in white, primary text in white and secondary text
  in muted grey;
- show `REMOTE` in small muted lettering below the Oberdesk wordmark;
- render the ID and one-time-password values in near-black on their white
  fields so both values remain legible;
- render the portable Windows installation notice as a solid `#b9f227` card
  with near-black text and controls instead of the upstream warning gradient;
- keep that notice compact and describe installation as enabling control of
  Windows UAC windows;
- keep a permanent footer in the left pane with the text
  `Система Helpdesk в Telegram:` and a clickable `oberdesk.ru →` link to
  `https://oberdesk.ru/`, including after the application is installed;
- replace user-visible `RustDesk` product references with `Oberdesk Remote` in
  an Oberdesk build, while retaining upstream technical identifiers and the
  required RustDesk attribution and license in the About page;
- show the RustDesk attribution only in the About page, not on the home
  screen;
- use the Oberdesk visual palette: `#0b0e13` background, `#141a23` panels and
  `#b9f227` accent;
- identify itself as `Oberdesk Remote` in Windows file metadata and in the
  application title bar;
- embed the Oberdesk icon in both the Windows application executable and the
  portable wrapper distributed to users;
- show `Об Oberdesk Remote` as the Russian About heading and link its Website
  entry to `https://oberdesk.ru/`;
- retain the RustDesk attribution and license in the About page;
- use `91.189.84.11` as its rendezvous server;
- validate that server with
  `gXVYC9jCgYeX4nbRlw31WueEBBnYyYfXMMGMsGcTb7E=`;
- support both incoming and outgoing connections;
- keep incoming and outgoing connections available without an account;
- contain no authentication, balance, subscription or per-connection billing
  flow.

## MVP commercial boundary

The MVP is free. Authentication and payments are not part of the current
product contract.

If real usage creates material infrastructure load, the first commercial
iteration will add authentication and a subscription. Per-connection billing
may be considered only if users reject the subscription model.

