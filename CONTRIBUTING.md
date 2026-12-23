# Contributing to F75 Morph

Thanks for helping. Bug reports, tested fixes and notes from other keyboards and systems are
all welcome.

## Reporting a bug

Open an issue with the **Bug report** form. The most useful details are your system, the
connection (2.4 GHz receiver, Bluetooth or cable), what you expected and what happened, and
the app's log:

| System | Log file |
| --- | --- |
| Windows | `%LOCALAPPDATA%\com.muhep.f75morph\logs\f75morph.log` |
| macOS | `~/Library/Logs/com.muhep.f75morph/f75morph.log` |
| Linux | `~/.local/share/com.muhep.f75morph/logs/f75morph.log` |

The log never contains what you type, but look it over before you attach it.

## Working on the code

You need Rust (see `rust-version` in `Cargo.toml`) and Node.js 22. On Linux also the packages
listed under [Build from source](README.md#build-from-source).

```sh
npm ci --prefix app/ui
cd app/src-tauri && ../ui/node_modules/.bin/tauri dev   # run the tray app
cargo run -p f75morph-cli -- get                          # or the CLI
```

Before you open a pull request, run what CI runs:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd app/ui && npm run format:check && npm run lint && npm run check && npm test
```

## Keyboard safety

The app talks to real hardware, so a few rules are fixed:

- Send only the commands described in [docs/protocol.md](docs/protocol.md). Do not try unknown
  command bytes on a keyboard.
- Never write the firmware, the key map or the bootloader.
- Every write reads the setting first, changes only the intended bytes and reads them back.
- Never log or store key presses.

If you find something new about the protocol, describe it in `docs/protocol.md` in your own
words, with how you observed it.

## Pull requests

- Keep one change per commit, with a short subject (50 characters or fewer) in the imperative,
  such as `fix(device): retry a lost read`.
- Say what you tested it on: system, connection and keyboard.
- By contributing you agree that your work is released under the project's
  [GPL-3.0-or-later](LICENSE) license.

Please follow the [Code of Conduct](CODE_OF_CONDUCT.md).
