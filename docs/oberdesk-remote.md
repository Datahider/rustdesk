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
- render the complete Oberdesk mark and wordmark in near-black on light
  surfaces so the initial `O` remains clearly legible;
- use the Oberdesk visual palette: `#0b0e13` background, `#141a23` panels and
  `#b9f227` accent;
- identify itself as `Oberdesk Remote` in Windows file metadata and in the
  application title bar;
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

