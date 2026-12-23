# f75morph — engineering rules

Unofficial, cross-platform (Windows / macOS / Linux) tray app and CLI for the AULA F75
keyboard. Not affiliated with AULA. These rules apply to every change, human or AI.

## 1. Hardware safety (non-negotiable)

The app talks to a real keyboard over vendor HID reports. A bad write can wipe settings or,
in the worst case, make the device unusable. These rules override everything below.

- Only send commands listed in `docs/protocol.md`. Never probe unknown command bytes.
- Keymap page/layer index must be 0..=3. Reads or writes with index >= 4 are forbidden
  (they hit volatile working memory). Enforce this in the type system (`Layer` enum), not
  with a runtime check alone.
- Never enter the bootloader / ISP mode. Never ship or run firmware updaters.
- Every write is read-modify-write on the smallest unit the link replaces as a whole: the
  full block on the cable, the mode chunk (chunk 1 plus the tail) on the receiver and
  Bluetooth. Validate what was read (complete, consistent, checksum, known field values),
  change only the intended bytes, write, read back that unit and verify. Abort on any
  mismatch without writing.
- Skip the write when the device already holds the target value (reduces flash wear).
- Throttle: never send bursts that starve the wireless link; pause between chunked
  transfers. No polling loops that query the device; prefer listening to notifications.
- Every write path must have a `--dry-run` equivalent and a test with a mock transport.

## 2. Toolchain and formatting

- Rust stable, edition 2024. MSRV is pinned in `Cargo.toml` (`rust-version`) and tested in CI.
- `cargo fmt` is the only formatter. Defaults apply: 4-space indent, no tabs,
  `max_width = 100`. Do not hand-format around rustfmt; do not add `#[rustfmt::skip]`
  except for byte tables, with a comment.
- Line endings LF (`.gitattributes`: `* text=auto eol=lf`). Files end with a newline.
- Imports: one `use` block per group, in order `std` / external crates / `crate::`,
  separated by a blank line. No glob imports except `use super::*;` in test modules
  and preludes.
- Comments only when they add something the code cannot say: a non-obvious reason, a
  protocol fact, a safety constraint, a workaround. No comments that restate the code,
  no doc comments on self-explanatory items (`/// Returns the mode.` on `fn mode()`),
  no section banners, no commented-out code. Prefer a clearer name over a comment.
  When a comment is needed: English, short, explains *why*, not *what*.

## 3. Lints (CI fails on any warning)

Configured once in the workspace `Cargo.toml`:

```toml
[workspace.lints.rust]
unsafe_code = "deny"            # allowed only in `platform/*`, see §7
unused_must_use = "deny"

[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "warn", priority = -1 }
unwrap_used = "deny"
expect_used = "warn"            # allowed with a message that states the invariant
panic = "deny"
todo = "deny"
dbg_macro = "deny"
print_stdout = "warn"           # CLI output goes through one module
indexing_slicing = "warn"       # protocol code must use .get() or checked ranges
cast_possible_truncation = "warn"
module_name_repetitions = "allow"
missing_errors_doc = "allow"    # error enums are self-describing; see §9
missing_panics_doc = "allow"
```

`#[allow(...)]` needs a comment with the reason and must be as narrow as possible
(item level, never crate level).

## 4. Workspace layout and separation of concerns

```
crates/
  f75-protocol/   pure logic: frames, checksums, config block, keymap, profiles.
                  No I/O, no threads, no OS APIs. 100% unit-testable.
  f75-device/     Transport trait + implementations (FF02 chunked, wired feature 06),
                  device discovery, hotplug events. Depends on f75-protocol.
  app-cli/        binary: CLI (clap). Thin layer over f75-device.
app/
  src-tauri/      Tauri 2 shell: tray, window, IPC commands. Thin layer that wires
                  config + device + UI. No protocol knowledge here.
  ui/             frontend (TypeScript + Svelte 5 + Vite). Talks only to IPC commands.
                  UI only shows features whose protocol is documented and tested.
docs/protocol.md  the protocol, written in our own words.
```

Dependency direction is one-way: `app -> f75-device -> f75-protocol`. A lower crate
never depends on a higher one. UI code never builds frames; protocol code never touches HID.

Inside a crate:
- One concept per module (`frame.rs`, `config_block.rs`, `keymap.rs`), not "utils".
- Public API is small and intentional; everything else is `pub(crate)` or private.
- Platform-specific code lives in `platform/{windows,macos,linux}.rs` behind `#[cfg]`, with
  one shared trait. No `#[cfg(target_os)]` sprinkled through business logic.

### Service structure (runtime)
- One **device worker thread** owns each open device handle. Everything else talks to it
  through a command channel (`std::sync::mpsc` or `crossbeam-channel`). No shared mutable
  device state, no locks around HID handles.
- The **UI thread** (tray event loop) only sends commands and renders state updates.
- The **hotplug watcher** emits `DeviceArrived` / `DeviceLeft` events into the same channel.
- No async runtime unless a real need appears; plain threads and channels are enough.

## 5. Design rules

- Make invalid states unrepresentable: newtypes and enums (`Mode::{Windows, Mac}`,
  `Layer::{Default, Fn1, Fn2, Tap}`, `KeyIndex(u8)` with a checked constructor).
- Parse, don't validate: raw bytes become typed values at the boundary
  (`ConfigBlock::parse(&[u8]) -> Result<ConfigBlock, ParseError>`); inner code never
  re-checks raw bytes.
- Functions do one thing. Soft limits: ~50 lines per function, ~400 lines per file,
  ~5 parameters (use a struct beyond that). Exceeding them needs a reason.
- Prefer composition and plain functions over traits; add a trait only when there are
  two real implementations (e.g. `Transport`: real HID + mock).
- No global mutable state. Configuration is loaded once and passed down.
- Constants for every magic number, named after the protocol meaning
  (`CMD_READ_CONFIG: u8 = 0x44`), defined in one place.

## 6. Errors, logging, panics

- Libraries (`f75-protocol`, `f75-device`) use `thiserror` enums with specific variants.
  The binary uses `anyhow` with `.context("...")` at each boundary.
- No `unwrap()` in non-test code. `expect("invariant: ...")` only for true invariants.
- The app must never panic on device input: malformed or partial reports are errors,
  not panics.
- Logging via `tracing`. Levels: `error` (user-visible failure), `warn` (recovered),
  `info` (mode changes, device connect), `debug` (frames, hex dumps). Never log key
  press data.
- User-facing messages are short and actionable; details go to the log.

## 7. `unsafe`

Denied by default. Allowed only in `platform/*` modules for OS APIs that have no safe
wrapper. Each `unsafe` block has a `// SAFETY:` comment explaining why it is sound.
Prefer well-maintained crates (`windows`, `io-kit-sys`, `udev`) over raw FFI.

## 8. Naming (Rust API Guidelines)

- `snake_case` functions/modules/variables, `UpperCamelCase` types/traits,
  `SCREAMING_SNAKE_CASE` constants. Acronyms as words: `HidDevice`, not `HIDDevice`.
- Conversions: `as_` (cheap borrow), `to_` (expensive), `into_` (consumes).
  Fallible constructors: `try_from` / `parse`. Getters without `get_` prefix.
- Booleans read as questions: `is_connected`, `has_tail`.

## 9. Documentation

- Doc comments (`///`) only where the name and types do not already say it: protocol
  meaning of a value, units, invariants, side effects on the device.
- A one-line `//!` at the top of a module only if its purpose is not obvious from its name.
- The protocol is explained once, in `docs/protocol.md`, not repeated across code comments;
  it is updated in the same change as any protocol code.
- README: install per OS, what works on which connection, the unofficial notice.

## 10. Testing

- Unit tests next to the code (`#[cfg(test)] mod tests`). Integration tests in `tests/`.
- Protocol tests use fixture frames written by hand from `docs/protocol.md`.
  Never commit raw USB captures (they can contain keystrokes from other devices).
- `proptest` for parsers and checksums: random input must never panic.
- Device logic is tested against a `MockTransport` that can drop, duplicate and reorder
  chunks (simulates Bluetooth loss).
- Tests that need real hardware are `#[ignore]` and documented; CI never touches hardware.
- A bug fix comes with a test that fails without the fix.

## 11. Dependencies

- Add a crate only when it saves real work; prefer widely used, maintained crates.
- `cargo deny` checks licenses (compatible with GPL-3.0: MIT, Apache-2.0, BSD, MPL-2.0…) and
  advisories in CI.
- `Cargo.lock` is committed (this is an application).

## 12. Git and CI

### Commits

Conventional Commits 1.0 plus the usual message rules (Chris Beams' "seven rules",
the kernel's "one logical change per patch").

- **Atomic:** one logical change per commit. If the subject needs "and", split it.
  A refactor a feature needs is its own commit, first.
- **Only its own files:** stage paths explicitly, never `git add -A`. No unrelated
  edits, stray or generated files (tracked lockfiles and `bindings.ts` only with the
  change that regenerated them).
- **Each commit builds and passes tests** on its own.
- **Subject:** `type(scope): summary`, imperative, lower case, no period,
  **at most 50 characters** (hard limit). Types: `feat` `fix` `refactor` `perf`
  `test` `docs` `build` `ci` `chore` `revert`. Scopes: `protocol` `device` `cli`
  `app` `ui`. Breaking change: `type(scope)!:` plus a `BREAKING CHANGE:` footer.
- **Body:** optional; blank line after the subject, lines **at most 72 characters**,
  a few lines on *why*, not how. Only what this diff contains.
- Fix-ups to unpushed commits are squashed into them; pushed history is never
  rewritten. No attribution trailers. Commit only when asked.

### CI

- CI on every push, on Windows, macOS and Linux:
  `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
  `cargo deny check`, MSRV build, and for `app/ui`: format check, lint, typecheck, tests.
- Never commit: `.claude/`, captures (`*.pcap`), dumps (`*.bin`), backups, vendor
  binaries or vendor code, personal paths or names.

## 13. Tauri 2 shell (`app/src-tauri`)

Security first: the webview is treated as untrusted input to the Rust side.

- Capabilities: one capability file per window, granting only the commands and plugins
  that window uses. No wildcard permissions. No `shell`, no broad `fs` scope, no `http`
  plugin. The app needs no network access at all.
- Strict CSP in `tauri.conf.json`: `default-src 'self'`; no remote scripts, styles, fonts
  or images; no `unsafe-eval`. All assets are bundled. No CDNs, no telemetry, no analytics.
- IPC commands are thin: deserialize, validate, forward to the device worker, return.
  Business logic never lives in a command handler or in the frontend.
- Every command argument is validated in Rust with typed structs (`serde` +
  `#[serde(deny_unknown_fields)]`), never trusted from the UI. Device writes from the UI
  go through the same read-modify-write path and safety checks as the CLI.
- Commands return `Result<T, AppError>`; `AppError` serializes to a stable
  `{ code, message }` shape. No panics across the IPC boundary.
- Long work never blocks the main thread: commands send to the device worker and await a
  reply; device state changes reach the UI as Tauri events (`device://state`).
- Command and event names, payload types: defined once in Rust and exported to
  TypeScript (`specta` / `tauri-specta`), never written twice by hand.
- Tray works with the window closed; closing the window hides it, quitting is explicit.
- Updater (if added later) must use signed updates; never auto-download unsigned code.

## 14. Frontend (`app/ui`)

- TypeScript `strict: true`, plus `noUncheckedIndexedAccess`. No `any`; use `unknown`
  and narrow. No `@ts-ignore` (use `@ts-expect-error` with a reason, if ever).
- Formatting: Prettier, `printWidth: 100`, 2-space indent, semicolons, single quotes,
  trailing commas. Linting: ESLint (typescript-eslint strict + svelte plugin); CI fails
  on warnings.
- Structure:
  - `lib/ipc/` the only place that calls `invoke` / `listen`; typed wrappers.
  - `lib/stores/` app state (device, profiles, settings); components never call IPC.
  - `lib/components/` presentational components; one component per file, ~200 lines max.
  - `routes/` or `views/` compose components into screens.
  - `lib/layout/` our own keyboard layout data (positions, sizes), drawn by us; never
    copied from vendor software or websites.
- Components receive data via props and emit events; no hidden global state.
- Optimistic UI is not allowed for device writes: show "applying", then the verified
  result from the device. Show errors with a retry, never silently.
- Accessibility: every control is reachable by keyboard, has a visible focus ring and an
  accessible name; color is never the only signal (the RGB editor shows values as text).
- i18n from day one: all user text in locale files (`en`, `tr`); no hard-coded strings.
- Styling: plain CSS with design tokens (CSS variables) for color, spacing, radius;
  light and dark themes follow the OS. No UI framework that pulls remote assets.
- Dependencies: minimal; each new npm package needs a reason in the PR. Lockfile
  committed; `npm audit` (or `pnpm audit`) in CI.
- Tests: Vitest for stores and logic; Playwright smoke test against a mocked IPC layer.

## 15. Definition of done

A change is done when: it compiles on all three targets, fmt/clippy/tests and the
frontend lint/typecheck/tests pass, non-obvious behavior is documented, `docs/protocol.md`
matches the code, and any device write path has a dry-run and a mock test.
