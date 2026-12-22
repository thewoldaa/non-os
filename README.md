# non-OS

[![build](https://github.com/thewoldaa/non-os/actions/workflows/build.yml/badge.svg)](https://github.com/thewoldaa/non-os/actions/workflows/build.yml)

A portable, bootable Linux system that runs entirely from a USB flash drive:
**Alpine Linux 3.25 + Rust tools**. Boot any UEFI PC into a live environment
without touching its internal disk — handy when you're away from your own
machine. Startup graphics use `vibe-gfx` from [vibeOS](https://github.com/DimitriFourny/vibeOS).

![splash](docs/screenshots/splash.png)

## Download

Grab the bootable image from the
[**latest release**](https://github.com/thewoldaa/non-os/releases/latest):
`nonos.img.xz` (verify with the included `.sha256` file), decompress it, and
write it to a USB flash drive (minimum 4 GB) with
[balenaEtcher](https://www.balena.io/etcher/) or Rufus in **DD Image** mode.

> ⚠️ Writing the image **erases everything** on the flash drive.

## Boot

1. On a Windows laptop with BitLocker, save your recovery key first.
2. Disable Secure Boot, then pick the USB drive in the boot menu.
3. Once booted:

   ```
   non-net    # Wi-Fi / LAN
   non-ai     # install Claude Code, OpenCode, Bun
   non-hw     # hardware report and drivers
   ```

## Build it yourself

**Via GitHub Actions (nothing to install):** open the
[**Actions tab**](https://github.com/thewoldaa/non-os/actions), run
**build**, then download the `nonos-image` artifact and decompress
`nonos.img.xz`.

**Via Docker:** `sh build.sh`, or in PowerShell:

    docker run --rm -v "${PWD}:/src" alpine:3.25 sh /src/build/build-image.sh

## Status

| Piece | State |
| --- | --- |
| UEFI boot chain, initramfs, squashfs + overlay | ✅ Passes the QEMU boot test in CI (Alpine kernel 7.3) |
| `non-hw`, `non-boot` | ✅ Unit tests pass; splash screen shown in QEMU |
| Full Alpine image (`build/build-image.sh`) | ✅ Builds in CI; download from Releases |
| Wi-Fi, Claude Code, real hardware | ⚠️ Not yet tested |
| Persistent storage (`non-vault`) | ❌ Not yet — everything is lost on shutdown |
| Mini desktop, `non-flash` | ❌ Not yet |

To add a laptop profile, run `non-hw` on the real machine and fill in
`profiles/advan-workplus.toml`.

## License and credits

Apache-2.0 (see `LICENSE`). The `libs/gfx` code and fonts under `assets/`
come from vibeOS (MIT, see `LICENSE-vibeOS` and `NOTICE`); Lato and
Source Code Pro fonts are under the SIL OFL 1.1 (see `assets/fonts/`).
