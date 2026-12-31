# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/) and this project adheres to
 (or is loosely based on) Semantic Versioning.

## [Unreleased]

### Changed

- Portable QEMU `qemu-v11.1.3` → `qemu-v11.2.0` (SHA-256 pins refreshed).
- Portable wimlib `wimlib-v1.14.5-50` → `wimlib-v1.14.5-67` (SHA-256 pins refreshed).
- virtio-win driver pack `drivers-20261109` → `drivers-20261228` (identical ISO bytes, tag-only bump).
- Routine maintenance: updated dependencies to their latest compatible versions. No functional changes.

## [0.3.10-alpha] - 2026-12-25

### Added

- [ci] Initial cross-platform binaries. See [releases](https://github.com/jzombie/windows-headless/releases).

### Changed

- Routine maintenance: updated dependencies to their latest compatible versions. No functional changes.

## [0.3.9-alpha] - 2026-12-15

### Added

- Locked JSON contracts: `schemas/provenance.v1.json` (build-media sidecar)
  and `schemas/test_record.v1.json` (one `tested-isos.jsonl` line) via
  `schema-seal` 0.2.1. Committed lockfiles fail `cargo test` on silent
  rewrites, breaking version bumps ship as a new id, and uncommitted
  lockfiles fail the commit gate.
- Fail-closed runtime validation on all three production paths:
  `build-media` validates before writing the sidecar, `install` validates
  the sidecar on load, and `TestRecord::append` validates before appending
  a log line. Struct/spec skew errors instead of corrupting data.

## [0.3.8-alpha] - 2026-12-10

### Changed

- Routine maintenance: updated dependencies to their latest compatible versions. No functional changes.

## [0.3.7-alpha] - 2026-11-30

### Changed

- CLI `clap` 4.6.7 → 4.6.9 (plus `clap_derive`).
- IPC `interprocess` 2.4.8 → 2.4.9.
- SSH stack `russh` 0.65.2 → 0.65.4 (drops transitive `generic-array` 1.4.5).
- HTTP transitive via `reqwest`: `url` 2.5.8 → 2.5.9, `form_urlencoded` 1.2.2 → 1.2.3.

### Security

- `curve25519-dalek` 5.0.0 → 5.1.0 (RUSTSEC-2026-0620).
- `url` 2.5.8 → 2.5.9 (RUSTSEC-2026-0592).
- `heapless` 0.9.3 → 0.9.4 (resolves unsound advisories RUSTSEC-2026-0574
  through RUSTSEC-2026-0582).
- `chrono` (RUSTSEC-2026-0543, unmaintained) remains transitive via
  `hadris-*`; ignored in `.cargo/audit.toml` and `.cargo/deny.toml` until a
  chrono-free hadris release ships.

## [0.3.6-alpha] - 2026-11-16

### Changed

- README setup leads with a clone-first checkout flow (the checkout keeps the
  cache in gitignored `./.cache`), with `cargo install windows-headless` as
  the registry alternative.
- README drops the unconditional "one command" framing: `run` drops into the
  guest shell on interactive terminals and supervises on piped/CI runs, with
  `--shell` / `--shell=false` forcing either way; the printed SSH connect
  command is scoped to supervise mode.

## [0.3.5-alpha] - 2026-11-16

### Changed

- IPC `interprocess` 2.4.7 → 2.4.8 (PR #54).
- Checksums `crc32fast` 1.5.4 → 1.5.5 (PR #53).
- SSH stack `russh` 0.65.1 → 0.65.2 (plus transitive `rsa` 0.10.0-rc.18 → 0.10.0,
  `ssh-key` 0.7.0-rc.11 → 0.7.0-rc.12, `elliptic-curve` 0.14.1 → 0.14.3,
  `crypto-bigint` 0.7.8 → 0.7.11, `ctutils` 0.4.5 → 0.4.8).
- HTTP/QUIC transitive via `reqwest`: `hyper` 1.11.1 → 1.12.0,
  `hyper-util` 0.1.20 → 0.1.21, `h2` 0.4.19 → 0.4.20,
  `rustls-webpki` 0.103.16 → 0.103.17,
  `webpki-root-certs` 1.0.11 → 1.0.12.

### Security

- Transitive via `reqwest` / `quinn`:
  `quinn-proto` 0.11.18 → 0.11.19 (RUSTSEC-2026-0523, RUSTSEC-2026-0524),
  `quinn-udp` 0.5.15 → 0.5.16 (RUSTSEC-2026-0538),
  `rustix` 1.1.5 → 1.1.6 (RUSTSEC-2026-0486).
- Yanked `crypto-bigint` 0.7.8 → 0.7.11 and `yoke` 0.8.3 → 0.8.4.
- Removed stale `RUSTSEC-2023-0071` ignores from `.cargo/deny.toml` and
  `.cargo/audit.toml`: `rsa` 0.10.0 final is no longer affected.

## [0.3.4-alpha] - 2026-11-10

### Changed

- SSH stack `russh` 0.65.0 → 0.65.1 (plus transitive cleanup: drops the
  `generic-array` 0.14.7 shim and `untrusted` pins).
- IPC `interprocess` 2.4.6 → 2.4.7 (plus `windows-sys` re-resolution on
  Windows-only paths 0.52.0 → 0.61.2; no effect on other platforms).
- Compression `flate2` 1.1.10 → 1.1.11.
- Checksums `crc32fast` 1.5.3 → 1.5.4.
- Portable QEMU `qemu-v11.1.2` → `qemu-v11.1.3` (SHA-256 pins refreshed).
- Portable wimlib `wimlib-v1.14.5-39` → `wimlib-v1.14.5-50` (SHA-256 pins refreshed).
- virtio-win driver pack `drivers-20261005` → `drivers-20261109` (identical ISO bytes, tag-only bump).

## [0.3.3-alpha] - 2026-10-31

### Changed

- README: clarified prerequisites, install flow, and driver behavior.
- Crate description updated.

## [0.3.2-alpha] - 2026-10-31

### Security

- SSH credentials are no longer printed to stderr. The `ready` and
  `already running` messages now show `ssh -p <port> <user>@127.0.0.1` and
  tell you to expect a credential prompt, instead of echoing the username and
  password in cleartext; test diagnostics in `src/ssh.rs` no longer dump probe
  or exec output either (GitHub code scanning alerts 6, 8, 9, 10, 11 —
  "Cleartext logging of sensitive information"). The `--shell` path is
  unchanged; only the logging changed.
- CI hardening: `.github/workflows/rust-lint.yml` and
  `.github/workflows/test-windows-pipeline.yml` now declare
  `permissions: contents: read` (least privilege; code scanning alerts 2, 3, 4,
  5, 12 — "Workflow does not contain permissions").

### Changed

- SSH stack `russh` 0.64.1 → 0.65.0 (plus transitive `pageant` 0.2.4 → 0.2.5
  and `errno`'s `windows-sys` re-resolution 0.61.2 → 0.52.0; Windows-only, no
  effect on other platforms).

## [0.3.1-alpha] - 2026-10-30

### Changed

- Runtime `tokio` 1.53.3 → 1.54.1 (plus transitive `windows-sys` re-resolution on
  Windows-only bindings: `quinn-udp`, `rustix`, `rustls-platform-verifier`, `tempfile`,
  and `winapi-util` move 0.61.2 → 0.52.0, while `errno`, `tokio`, and `mio` stay on
  0.61.2; both lines remain in the graph. Windows-only, no effect on other platforms).
- Compression `liblzma` 0.4.8 → 0.4.9.
- Checksums `crc32fast` 1.5.2 → 1.5.3.

## [0.3.0-alpha] - 2026-10-25

### Changed

- Runtime `tokio` 1.53.2 → 1.53.3 (plus transitive `windows-sys` 0.52.0 → 0.61.2).
- JSON `serde_json` 1.0.151 → 1.0.154.
- Hashing `sha2` 0.11.0 → 0.11.1.
- IPC `interprocess` 2.4.4 → 2.4.6.
- Security (transitive via `russh` / `reqwest`, `cargo deny` clean again):
  `crypto-bigint` 0.7.5 → 0.7.8 (RUSTSEC-2026-0387),
  `ctutils` 0.4.3 → 0.4.5 (RUSTSEC-2026-0385),
  `rustls` 0.23.45 → 0.23.46 (RUSTSEC-2026-0346/0347/0348/0349),
  `rustls-webpki` 0.103.15 → 0.103.16 (RUSTSEC-2026-0382),
  `webpki-root-certs` 1.0.9 → 1.0.11 (RUSTSEC-2026-0383).
- Yanked `yoke-derive` 0.8.3 → 0.8.4.

### Fixed

- Windows ISO naming is retail-only: the fetch cache slot is now
  `Windows11_Client.iso`, `examples/boot.rs` uses it, and the env vars are
  `WIN11_ISO_URL` / `WIN11_ISO_SHA256`. Non-retail (Enterprise/OEM) media
  remains untested; proven installs are retail.

## [0.2.0-alpha] - 2026-10-12

### Changed

- SSH stack `russh` 0.52.1 → 0.64.1 (plus transitive updates).
- PNG decoder `png` 0.17.16 → 0.18.1.
- ISO helpers `hadris-fat` / `hadris-udf` 2.4.0 → 2.5.0.
- Runtime `tokio` 1.53.1 → 1.53.2.
- Portable QEMU `qemu-v11.1.1-48` → `qemu-v11.1.2` (SHA-256 pins refreshed).
- virtio-win driver pack `drivers-20260925` → `drivers-20261005` (identical ISO bytes, tag-only bump).

## [0.1.0-alpha] - 2026-10-11

First public shape (`0.1.0-alpha`): one command takes a Microsoft ISO and
hands back SSH into a headless Windows 11 VM. Tested on macOS (Apple
Silicon) and Linux (amd64 + arm64); Intel Macs are not supported.

### Added

- `build` / `run` flow: build the installer image from your ISO, boot it,
  and wait for SSH, or `run --win-iso` to do it all in one command.
- Docker-style sizing: `--memory 8g --cpus 8 --disk-size 128g`
  (`--smp` still works as an alias of `--cpus`).
- Automatic dependency provisioning: portable QEMU, wimlib, virtio
  drivers, and OpenSSH are fetched into a project cache on first run.
- Download integrity: every auto-downloaded byte is verified against
  hardcoded SHA-256 pins; `verify-pins` checks them all without installing.
- Watchable installs: follow along live over VNC with screenshots saved
  as it goes; if a boot dies, the log tells you what was on screen and
  why, instead of leaving you guessing.
- Proven-install log: each green install records itself in
  `tested-isos.jsonl` and refreshes the README's Tested table.
- Fast reboots: the first proven boot state is snapshotted, and later
  boots rewind straight to it.
- Rust library surface: `VmConfig`, `HeadlessVmBuilder`, `DiskManager`,
  and friends are exported for programmatic use.

### Prerequisites

- A recent Rust toolchain (1.85+); no prebuilt binaries yet.
- Guest arch must match host arch (ARM Windows on Apple Silicon Macs).
