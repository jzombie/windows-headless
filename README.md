# windows-headless

[![Made with Rust](https://img.shields.io/badge/Made%20with-Rust-black?&logo=Rust)](https://www.rust-lang.org/) [![crates.io](https://img.shields.io/crates/v/windows-headless.svg?style=flat-square)](https://crates.io/crates/windows-headless) [![Documentation](https://docs.rs/windows-headless/badge.svg)](https://docs.rs/windows-headless) [![build](https://img.shields.io/github/actions/workflow/status/jzombie/windows-headless/test-windows-pipeline.yml?style=flat-square&label=build)](https://github.com/jzombie/windows-headless/actions/workflows/test-windows-pipeline.yml) [![MIT licensed](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](./LICENSE-MIT) [![Apache 2.0 licensed](https://img.shields.io/badge/License-Apache%202.0-blue.svg?style=flat-square)](./LICENSE-APACHE)

Develop and test Windows command-line tools from macOS or Linux, over SSH.

Input: Microsoft retail ISO ([amd64](https://www.microsoft.com/en-us/software-download/windows11) / [arm64](https://www.microsoft.com/en-us/software-download/windows11arm64)).

Output: SSH shell running Windows 11.

![ssh shell on mac](assets/win-ssh-on-mac.png)

[Setup](#commands): install, then run. Provisions a real VM in-process, unattended. No daemon, no GUI, no host packages, no Docker, no nested virtualization.

| Installer 16% | Installer 56% | Installer 94% | Reboot (TianoCore) | Lock/idle (SSH-ready) |
|---|---|---|---|---|
| ![installer progress](assets/installer-16pct.png) | ![installer progress](assets/installer-56pct.png) | ![installer progress](assets/installer-94pct.png) | ![firmware boot art](assets/reboot-tianocore.png) | ![lock/idle](assets/lock-idle.png) |

<sub>A [kNN classifier](./src/screen_knn.rs) labels each frame (installer progress, OOBE, firmware boot art, lock/idle, error states) with limited accuracy. It can misread. Motion sensing tracks aliveness on its own.</sub>

<sub>Frames are captured headless by the installer itself, only during install. See [Where things live](#where-things-live).</sub>

**Contents**

- [Prerequisites](#prerequisites)
- [Commands](#commands)
  - [Install](#install)
- [Where things live](#where-things-live)
- [Drivers](#drivers)
- [Snapshots](#snapshots)
- [Tested](#tested)
- [Not tested](#not-tested)
- [Download Integrity & Security](#download-integrity--security)
- [Troubleshooting](#troubleshooting)
- [License](#license)


**STATUS: ALPHA (rock-solid and very performant on macOS [Apple Silicon M1+]; older Intel processors running Linux [circa-2015] work well, but have sometimes struggled with initial SSH handoff).**  

[Tested](#tested) on macOS (Apple Silicon) and Linux (amd64, arm64). Intel Macs unsupported. Windows hosts [untested](#not-tested). See [Troubleshooting](#troubleshooting) on failure.

> Remaining dependencies download automatically on first run and execute from
> the cache. Host stays clean. See [Install](#commands): the prebuilt binary
> needs no Rust toolchain.
>
> First install: use all defaults. A green default install separates pipeline
> faults from configuration faults. Tune after. Artifact locations:
> [Where things live](#where-things-live).

QEMU, wimlib, and virtio-win builds come from
[lab-qemu-portable](https://github.com/jzombie/lab-qemu-portable): portable
zero-install binaries for Windows, Linux, and macOS. Downloaded and
SHA-256-verified into the cache on first run.

## Prerequisites

- Host: macOS (Apple Silicon) or Linux (amd64, arm64). Intel Macs are
  unsupported; Windows hosts are [untested](#not-tested).
- Microsoft retail Windows 11 ISO for your host arch (`en-US` tested;
  [amd64](https://www.microsoft.com/en-us/software-download/windows11) /
  [arm64](https://www.microsoft.com/en-us/software-download/windows11arm64)).
  Guest arch must match host arch.

That’s everything for the prebuilt binary: no Rust toolchain or other host
packages needed (see [Install](#commands)). Everything else downloads on
first run. Rust appears only in that section’s collapsed
build-from-source details.

## Commands

### Install

**Prebuilt binary (no Rust needed).** From the
[latest release](https://github.com/jzombie/windows-headless/releases/latest):

Linux/macOS:

```sh
curl -fsSL https://github.com/jzombie/windows-headless/releases/latest/download/install.sh | bash
```

Windows (PowerShell):

```powershell
irm https://github.com/jzombie/windows-headless/releases/latest/download/install.ps1 | iex
```

> [!NOTE]
> Windows *host* installs are unproven. Please see the [tested](#tested) section of the README.
>
> `cargo install` and the install scripts use different locations: neither upgrades the other.

<details>
<summary><strong>Building from source / Cargo install (needs Rust 1.85+)</strong></summary>

Get Rust via [rustup](https://rustup.rs), then either install from the Cargo
registry:

```sh
cargo install --locked windows-headless@0.4.0-alpha
```

or clone the repo and use `cargo run --release --` in place of
`windows-headless` in the commands below:

```sh
git clone https://github.com/jzombie/windows-headless
cd windows-headless
```

Runs from a checkout keep the cache in `./.cache` (gitignored, next to the
tree); installed binaries (prebuilt or `cargo install`) use the OS user
cache instead.

</details>

```sh
# Build the installer, boot the VM, drop into the guest shell over SSH.
# Interactive terminals land in the shell; piped/CI runs supervise instead
# (--shell / --shell=false forces either way).
windows-headless run --win-iso <PATH_TO_WIN_ISO>

# Or split: build once, boot on demand.
windows-headless build --win-iso <PATH_TO_WIN_ISO>
windows-headless run
```

Docker-style sizing: `--memory 8g --cpus 8 --disk-size 128g`
(defaults `4g`, `4`, `64g`). Bare digits use legacy units (memory MB, disk
GB). Floors: 2g RAM, 32g disk. `--smp` aliases `--cpus`. Applies to installs;
`run --win-iso` honors the same flags.

Connect:
- SSH: `ssh -p 2232 AdminUser@127.0.0.1`, password `P@ssw0rd123!`
  (`--username` / `--password` override; supervise mode prints the exact
  command when ready).
- VNC: `vnc://127.0.0.1:5910`, password `demo2026`.

Watch:
- Screenshots to `<cache>/vms/win11/screenshots/` every 60s
  (`--screenshots-every-secs`, `0` disables). Frames shown above.
- In-memory screen classification between saves: kNN nearest-exemplar match every
  10s on hardware accel, 30s on TCG (`--classify-every-secs`, `0` disables).
  States: installer progress, OOBE, firmware boot art, lock/idle, plus error
  states (modal dialog, UEFI shell, recovery).
- Alerts require error state AND idle guest (no disk I/O, no growth). Active
  guests never alert. Classification misreads; pixel-change motion sensing
  tracks aliveness independently.
- Dead boots terminate with a diagnosis block: latest frame path, screen
  state, last serial line, firmware reboot count.

## Where things live

Single cache root, reported at startup as `cache: <path> (<source>)`.
Resolution: `$WINDOWS_HEADLESS_*_DIR` override, `<project>/.cache`, OS user
cache dir. Layout:

```text
<cache>/
  qemu-portable/<tag>/...   # portable QEMU tree (bin/qemu-system-*, qemu-img)
  wimlib-portable/<tag>/... # wimlib-imagex used to build installer media
  iso/                      # downloaded virtio-win.iso + OpenSSH zips (+ .sha256)
  media/winusb.dmg          # built installer image (+ .json provenance sidecar)
  vms/win11/                # the VM: disk.qcow2 (+ .golden sidecar),
                            # VARS.fd, qemu.pid, install.log (QEMU output),
                            # screenshots/*.png; live snapshot files when saved:
                            # golden-live.state, VARS.fd.golden-live,
                            # disk-live-overlay.qcow2, disk.qcow2.golden-live
```

Per-group overrides: `$WINDOWS_HEADLESS_QEMU_DIR`, `$WINDOWS_HEADLESS_ISO_DIR`,
`$WINDOWS_HEADLESS_MEDIA_DIR`, `$WINDOWS_HEADLESS_VM_DIR`.

Uninstall: delete the cache root. Hypervisor, disk, snapshots, media, and
downloads all live under it. Host untouched: no packages, drivers, or
services. (With per-group overrides set, delete each directory instead.)

## Drivers

One third-party driver, from the pinned virtio-win ISO. Installed automatically
during Setup: the specialize pass runs `pnputil /add-driver ... /install` off
the staged media.

- **Network: Red Hat VirtIO NetKVM** (`NetKVM/w11/<arch>`). Guest NIC is
  `virtio-net-pci`; without this driver the guest has no network, hence no SSH.

Remainder inbox:

- **Storage: none.** NVMe disk on Windows' built-in `stornvme`. No `viostor`.
- **GPU: none.** `ramfb` framebuffer for VNC and screenshots. No virtio-gpu,
  QXL, or vendor driver. Software rendering only.

No automated driver upgrades; update manually in the guest if needed. Adopting
newly pinned drivers requires a media rebuild and a reinstall from scratch.

Hidden debug tier (`install`, `setup`, `build-media`, `fetch-*`, `gen`, `report`, `overlay`, `stop`, `guest`): absent from `--help`, invocable by name for stage-by-stage forensics.

> Also a Rust library: thin CLI over exported `VmConfig`, `HeadlessVmBuilder`, `DiskManager`.

## Snapshots

Golden rewind is the default. First golden snapshot is automatic: `build`
(and `run --win-iso` on a missing disk) verifies the shell, then saves disk
state. Every later `run` rewinds first. Dirty stops (Ctrl-C) cannot leave the
next boot in Recovery.

```sh
# Terminal 1: boot and leave it running (`run` blocks).
windows-headless run
```

```sh
# Terminal 2: re-take golden from the running guest (verifies shell, clean
# shutdown, snapshot). Next `run` resumes the new state.
windows-headless snapshot
```

Live resume (experimental) also saves RAM: `run --live` restores the
running guest with no boot.

```sh
# Terminal 1: boot and leave it running.
windows-headless run
```

```sh
# Terminal 2: save live state (brief guest stun; guest keeps running).
windows-headless snapshot --live
```

```sh
# Stop the guest first (Ctrl-C terminal 1, or `stop`), then resume with no boot.
# A missing piece (overlay, VARS backup, migration stream) fails loudly
# rather than booting a half-state.
windows-headless run --live
```

Golden and live coexist as separate sidecars; `run` selects by flag. Plain
`run` rewinds to golden and loudly drops orphaned live overlays. `run --live`
skips the rewind and requires every live piece, else refuses. New installs
void both. Re-taking overwrites that type only. One `snapshot` at a time
(the [QMP](https://www.qemu.org/docs/master/interop/qmp-spec.html) control
channel admits a single client).

Storage: golden is one named snapshot inside `disk.qcow2` (re-taking replaces
it; nothing accumulates). Live state is separate files beside the disk,
consumed or dropped on resume, never merged. Filenames:
[Where things live](#where-things-live).

Rewind is CPU-bound (firmware + Windows boot); live is I/O-bound (2-3 GB
stream + settle). Apple Silicon, cache on external USB: rewind wins (~19s
spawn-to-SSH vs ~23s live; fast boot, slow USB stream). Older Intel i7,
internal SSD: live wins (slow boot, fast stream). Live costs multi-GB
sidecars. Benchmark `run` vs `run --live` on your hardware; default to rewind
unless live measures faster.

## Tested

Proven installs, logged by `install` to [tested-isos.jsonl](./tested-isos.jsonl) (`*` = dirty tree).

| Date | ISO | Arch | Accel | Host | QEMU | wimlib | virtio | Commit | Result |
|---|---|---|---|---|---|---|---|---|---|
| 2027-01-01 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | hvf | macos 26.7.4 | [qemu-v11.2.0](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.2.0) | [wimlib-v1.14.5-67](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-67) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [a0e9b6d](https://github.com/jzombie/windows-headless/commit/a0e9b6da81fe) | ssh-banner |
| 2027-01-01 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 26.04.1 LTS | [qemu-v11.2.0](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.2.0) | [wimlib-v1.14.5-67](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-67) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [a0e9b6d](https://github.com/jzombie/windows-headless/commit/a0e9b6da81fe) | ssh-banner |
| 2026-12-26 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 26.04.1 LTS | [qemu-v11.1.3](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.3) | [wimlib-v1.14.5-50](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-50) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [a246a54](https://github.com/jzombie/windows-headless/commit/a246a54571ab) | ssh-banner |
| 2026-12-20 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | hvf | macos 26.7.4 | [qemu-v11.1.3](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.3) | [wimlib-v1.14.5-50](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-50) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [823c0f5](https://github.com/jzombie/windows-headless/commit/823c0f53ac52) | ssh-banner |
| 2026-12-15 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 26.04.1 LTS | [qemu-v11.1.3](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.3) | [wimlib-v1.14.5-50](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-50) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [28597e8](https://github.com/jzombie/windows-headless/commit/28597e821590) | ssh-banner |
| 2026-12-10 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 26.04.1 LTS | [qemu-v11.1.3](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.3) | [wimlib-v1.14.5-50](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-50) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [192acb2](https://github.com/jzombie/windows-headless/commit/192acb2b02fb) | ssh-banner |
| 2026-11-30 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 26.04.1 LTS | [qemu-v11.1.3](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.3) | [wimlib-v1.14.5-50](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-50) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [1002796](https://github.com/jzombie/windows-headless/commit/1002796b8318) | ssh-banner |
| 2026-11-16 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 26.04.1 LTS | [qemu-v11.1.3](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.3) | [wimlib-v1.14.5-50](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-50) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [f4f43b7](https://github.com/jzombie/windows-headless/commit/f4f43b77b55f) | ssh-banner |
| 2026-11-10 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | hvf | macos 26.6.2 | [qemu-v11.1.3](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.3) | [wimlib-v1.14.5-50](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-50) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [1fef088](https://github.com/jzombie/windows-headless/commit/1fef0889e49d) | ssh-banner |
| 2026-10-31 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 24.04.5 LTS | [qemu-v11.1.2](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.2) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [523cd19](https://github.com/jzombie/windows-headless/commit/523cd196d6c5) | ssh-banner |
| 2026-10-30 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 24.04.5 LTS | [qemu-v11.1.2](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.2) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [e99a722](https://github.com/jzombie/windows-headless/commit/e99a722fca00) | ssh-banner |
| 2026-10-25 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 24.04.5 LTS | [qemu-v11.1.2](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.2) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [1970285](https://github.com/jzombie/windows-headless/commit/197028595f20) | ssh-banner |
| 2026-10-25 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | hvf | macos 26.6.2 | [qemu-v11.1.2](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.2) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [eb8575e](https://github.com/jzombie/windows-headless/commit/eb8575e51b04) | ssh-banner |
| 2026-10-12 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | hvf | macos 26.6.2 | [qemu-v11.1.2](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.2) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [77c796b](https://github.com/jzombie/windows-headless/commit/77c796b0466f) | ssh-banner |
| 2026-10-12 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 24.04.5 LTS | [qemu-v11.1.2](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.2) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [f726b22](https://github.com/jzombie/windows-headless/commit/f726b22443db) | ssh-banner |
| 2026-10-12 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 24.04.5 LTS | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [fd9cde7](https://github.com/jzombie/windows-headless/commit/fd9cde705551) | ssh-banner |
| 2026-10-08 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 26.04.1 LTS | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [16e14b0](https://github.com/jzombie/windows-headless/commit/16e14b08c4a1) | ssh-banner |
| 2026-10-08 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | hvf | macos 26.6.2 | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | 8fa0b0e* | ssh-banner |
| 2026-10-08 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | hvf | macos 26.6.2 | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | 2247379* | ssh-banner |
| 2026-10-07 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | hvf | macos 26.6.2 | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [378eccf](https://github.com/jzombie/windows-headless/commit/378eccf79a23) | ssh-banner |
| 2026-10-06 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | hvf | macos 26.6.2 | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [20f689f](https://github.com/jzombie/windows-headless/commit/20f689f26d89) | ssh-banner |
| 2026-10-05 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | tcg | linux Ubuntu 26.04 LTS | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [20f689f](https://github.com/jzombie/windows-headless/commit/20f689f26d89) | ssh-banner |
| 2026-10-05 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 26.04.1 LTS | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [d626a29](https://github.com/jzombie/windows-headless/commit/d626a29d0abf) | ssh-banner |
| 2026-10-05 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | hvf | macos 26.6.2 | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | 03d08e5* | ssh-banner |
| 2026-10-05 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | hvf | macos 26.6.2 | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [c00c958](https://github.com/jzombie/windows-headless/commit/c00c95839c56) | ssh-banner |
| 2026-10-04 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 26.04.1 LTS | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [c369131](https://github.com/jzombie/windows-headless/commit/c36913109b1d) | ssh-banner |
| 2026-10-02 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | hvf | macos 26.6.2 | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [51606bf](https://github.com/jzombie/windows-headless/commit/51606bf345ba) | ssh-banner |
| 2026-10-02 | Windows11_Client_x64_en-us_26300_9457.iso | amd64 | kvm | linux Ubuntu 26.04.1 LTS | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [c077bbc](https://github.com/jzombie/windows-headless/commit/c077bbcff71d) | ssh-banner |
| 2026-10-02 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | tcg | linux Ubuntu 26.04 LTS | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [088e297](https://github.com/jzombie/windows-headless/commit/088e297df38f) | ssh-banner |
| 2026-10-01 | Windows11_Client_arm64_en-us_26300_9457.iso | arm64 | hvf | macos 26.6.2 | [qemu-v11.1.1-48](https://github.com/jzombie/lab-qemu-portable/releases/tag/qemu-v11.1.1-48) | [wimlib-v1.14.5-39](https://github.com/jzombie/lab-qemu-portable/releases/tag/wimlib-v1.14.5-39) | [303f7ae](https://github.com/jzombie/lab-qemu-portable/releases/tag/drivers-20261228) | [29b32fc](https://github.com/jzombie/windows-headless/commit/29b32fc96e3d) | ssh-banner |

## Not tested

Proven: English retail ISO on macOS Apple Silicon, linux/amd64, linux/arm64 (table above). Below is untested. It may work, fail loudly, or fail silently. Reports with logs welcome.

- **Non-English installs.** Only `en-US` media tested. The install chain rebuilds media as `en-US`, the answer file selects the `Windows 11 Pro` image, and guest verification parses English command output.
- **Other hosts.** Logged installs exist for `macos / aarch64`, `linux / amd64`, `linux / aarch64` (table above). The `linux / aarch64` runs executed inside an OrbStack Linux VM (nested), not bare metal. Accel recorded per run.
- **Windows hosts.** No proven install on a Windows host (table above). The portable tree ships a Windows QEMU build; the install path there is unexercised.
- **No mixed archs.** Guest arch matches host arch (ARM Windows on Apple Silicon, x64 Windows on x64 Linux). HVF/KVM require it. Cross-arch guests (x64 Windows on macOS) are untested and unsupported: TCG fallback at 5x to 15x slowdown, if they boot.
- **Non-retail media.** Proven installs used retail ISOs (table above). Enterprise, OEM, and other non-retail media never exercised against this [answer file](./templates/autounattend.xml).

## Download Integrity & Security

Provisioning downloads third-party binaries. Hash enforcement:

| Artifact | Source | Hash Enforced? | Security Guarantee |
|---|---|---|---|
| **`qemu-portable`** & **`wimlib-portable`** | Auto-download ([releases](https://github.com/jzombie/lab-qemu-portable/releases)) | **YES (Pinned)** | The downloaded bytes are strictly verified against hardcoded SHA-256 pins in `src/pins.rs`. |
| **`virtio-win.iso`** | Auto-download ([releases](https://github.com/jzombie/lab-qemu-portable/releases)) | **YES (Pinned)** | The downloaded bytes are strictly verified against hardcoded SHA-256 pins in `src/pins.rs`. |
| **OpenSSH Archive** | Auto-download ([releases](https://github.com/PowerShell/Win32-OpenSSH/releases)) | **YES (Pinned)** | The downloaded bytes are strictly verified against hardcoded SHA-256 pins in `src/pins.rs`. |
| **Windows 11 ISO** | User-supplied | **NO (Opt-in)** | Microsoft URLs rotate. Validated via TLS and ISO9660 magic bytes only, unless pinned explicitly via `--win-iso-sha256`. |

*Trust root for auto-downloaded components: `src/pins.rs`.* Hash mismatch aborts. Custom URLs (e.g. `--virtio-iso-url`) rely on TLS alone unless hash flags are provided.

Run `windows-headless verify-pins` to check every pin without installing. Covers all platforms (macos-arm64, linux-x86_64, linux-aarch64) from any single runner: release metadata is platform-independent, so one CI job verifies every arch.

## Troubleshooting

**macOS Gatekeeper:** If you manually download and extract release archives via a web browser, macOS will quarantine the files. Clear the attributes manually before running: `xattr -dr com.apple.quarantine <cache-dir>` (see [Where things live](#where-things-live) for location of `cache-dir`).

**If SSH prompt is never reached**

- Lockscreen in screenshots with no SSH is normal mid-install. Typical time to SSH on macOS: 10-15 minutes from first boot. Observed outliers to 18 minutes.
- Slow or virtualized hardware (older machines, [OrbStack](https://orbstack.dev/) on macOS) takes considerably longer. After the first stable prompt, take a [live snapshot](#snapshots); subsequent `run --live` restores in seconds.

**Check [Not tested](#not-tested)**

Unsupported platforms, archs, and media are listed there.

**Something else?**

- Failing on non-default params (custom user/password, sizing)? Re-run defaults as a canary first.
- Otherwise [open an issue](https://github.com/jzombie/windows-headless/issues/new).

## License

`windows-headless` is primarily distributed under the terms of both the [MIT license](./LICENSE-MIT) and the [Apache License (Version 2.0)](./LICENSE-APACHE).
