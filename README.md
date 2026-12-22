# non-OS 0.1 (tahap M1)

OS portable di flashdisk: Alpine Linux 3.25 + komponen Rust. Grafis startup memakai `vibe-gfx` dari vibeOS.

![splash](docs/screenshots/splash.png)

## Membuat image

**Lewat GitHub (tidak perlu memasang apa pun):** unggah folder ini ke repo GitHub, buka tab
**Actions**, jalankan **build**, lalu unduh artifact `nonos-image`. Ekstrak `nonos.img.xz`.

**Lewat Docker:** `sh build.sh`, atau di PowerShell:

    docker run --rm -v "${PWD}:/src" alpine:3.25 sh /src/build/build-image.sh

## Menulis ke flashdisk (semua isi flashdisk terhapus)

Pakai balenaEtcher, atau Rufus dengan mode **DD Image**. Ukuran flashdisk minimal 4 GB.

## Boot

1. Laptop Windows dengan BitLocker: simpan recovery key dulu.
2. Matikan Secure Boot, lalu pilih USB di menu boot.
3. Setelah masuk:

       non-net    # Wi-Fi / LAN
       non-ai     # pasang Claude Code, OpenCode, Bun
       non-hw     # laporan hardware dan driver

## Status

| Bagian | Keadaan |
| --- | --- |
| Rantai boot UEFI, initramfs, squashfs + overlay | Lulus di QEMU memakai kernel Ubuntu sebagai pengganti |
| `non-hw`, `non-boot` | Lulus tes dan tampil di QEMU |
| Image Alpine penuh (`build/build-image.sh`) | **Belum pernah dibangun**. Run Actions pertama adalah ujinya |
| Wi-Fi, Claude Code, laptop asli | **Belum diuji** |
| Penyimpanan permanen (`non-vault`) | Belum dibuat: semua hilang saat dimatikan |
| Desktop mini, `non-flash` | Belum dibuat |

Untuk menambah profil laptop, jalankan `non-hw` di unit asli lalu isi `profiles/advan-workplus.toml`.
