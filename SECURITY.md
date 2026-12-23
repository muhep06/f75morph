# Security

## Reporting a vulnerability

Please do not open a public issue. Report it privately through
[GitHub's private vulnerability reporting](https://github.com/muhep06/f75morph/security/advisories/new).
You will get an answer within a week.

## Supported versions

Only the latest release gets fixes. The app updates itself on macOS and Windows; on Linux
install the newest `.deb`.

## What the app can reach

F75 Morph opens only the AULA F75's settings channel. It does not read key presses, does not
write the firmware, and connects to the internet only to check GitHub for a new release. Updates
are signed, and the app refuses one whose signature does not match.
