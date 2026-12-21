# Wine Distribution License and Redistribution Review

**Date**: 2026-12-21
**Distribution**: `iagodpassos/wine-macos-arm64` v12.0-rc3
**Package**: `wine-devel-12.0-rc3-macos-arm64.tar.xz`
**SHA-256**: `621c1dae0f67083f571506dffc5287a8cbed734f88f6b1199b0d7c2c3414cb0c`

## 1. License Identification

| Component | SPDX Identifier | Notes |
|-----------|----------------|-------|
| Wine (core) | `LGPL-2.1-or-later` | Upstream WineHQ, wine-12.0-rc3 development tag |
| Mach9 patches | `LGPL-2.1-or-later` | FEX-on-macOS patches by Alexander Theißen (athei/wine) |
| FEX-Emu | `MIT` | x86/x64 emulation layer (FEX-Emu/FEX, Mach9 fork) |
| libinotify-kqueue | `MIT` | Directory change notification support |
| gmp | `LGPL-3.0-or-later` / `GPL-3.0-or-later` | Bundled library |
| nettle | `LGPL-3.0-or-later` | Bundled library |
| libidn2 | `LGPL-3.0-or-later` | Bundled library |
| libunistring | `LGPL-3.0-or-later` | Bundled library |
| libtasn1 | `LGPL-3.0-or-later` | Bundled library |
| gnutls | `LGPL-2.1-or-later` / `GPL-3.0-or-later` | Bundled library |
| libpng | `Libpng` (libpng-2.0) | Bundled library |
| freetype | `FTL` (FreeType License) / `GPL-2.0-or-later` | Bundled library |
| brotli | `MIT` | Bundled library |
| p11-kit | `MIT` / `BSD-3-Clause` | Bundled library |
| gettext | `GPL-3.0-or-later` | Bundled library |

All license texts are bundled in the package under `share/licenses/`.

## 2. Attribution

Required attribution is satisfied by:

- The package itself includes all license texts in `share/licenses/`
- GameBridge's runtime manifest records the primary license (LGPL-2.1-or-later)
  and attribution text
- GameBridge's about page / third-party notices should reference:
  - Wine contributors — https://www.winehq.org
  - FEX-Emu contributors — https://github.com/FEX-Emu/FEX
  - Mach9 — Alexander Theißen
  - libinotify-kqueue — https://github.com/dmatveev/libinotify-kqueue

## 3. Source Offer

The LGPL-2.1-or-later license requires that recipients have the ability to
obtain the corresponding source code. This distribution provides this in two ways:

1. **Source tarball**: Each release includes `wine-devel-12.0-rc3-sources.tar`
   containing the Wine tag, build repository, libinotify-kqueue, and the source
   of each bundled library with the Homebrew formula that built it.
   URL: `https://github.com/iagodpassos/wine-macos-arm64/releases/download/v12.0-rc3/wine-devel-12.0-rc3-sources.tar`

2. **Upstream sources**: All components are available from their respective
   upstream repositories (wine-mirror/wine, FEX-Emu/FEX, etc.).

GameBridge records the source tarball URL in the runtime manifest's license
attribution field, satisfying the written offer requirement.

## 4. Redistribution Review

GameBridge does **not** redistribute Wine binaries. Instead:

- GameBridge downloads the package directly from the upstream release source
  (GitHub Releases of `iagodpassos/wine-macos-arm64`)
- The package is stored in GameBridge's application data directory after
  download, checksum verification, and extraction
- GameBridge does not mirror, modify, or repackage the Wine binaries

This model — downloading from the upstream source at the user's request — does
not constitute redistribution by GameBridge under the LGPL. The LGPL obligations
(followed by the upstream distributor, iagodpassos) are:

- Provide license texts (done: bundled in `share/licenses/`)
- Provide source offer (done: source tarball in the same release)
- Allow modification and relinking (users can modify the extracted files)

## 5. Trademark

- "Wine" is a trademark of WineHQ. GameBridge uses the name "Wine" only to
  describe the runtime category, not as GameBridge branding.
- GameBridge's own branding does not use the Wine logo or name.
- The runtime display name "Wine 12.0-rc3 (macOS ARM64)" is descriptive,
  referring to the upstream project.

## 6. Bundled Components Review

Each bundled library's license was reviewed individually:

- **Permissive (MIT, BSD, libpng, FTL)**: FEX-Emu, libinotify-kqueue, brotli,
  p11-kit, libpng, freetype — no copyleft obligations; license texts bundled.
- **LGPL libraries**: gmp, nettle, libidn2, libunistring, libtasn1, gnutls —
  dynamic linking only; license texts bundled; source available from upstream
  and in the source tarball.
- **GPL libraries**: gettext — license text bundled; source available upstream.

No copyleft license requires GameBridge (the downloader/launcher) to adopt
copyleft terms, because GameBridge does not distribute or link against these
libraries. The libraries are used only by the Wine runtime itself.

## 7. Conclusion

The `iagodpassos/wine-macos-arm64` v12.0-rc3 distribution is approved for
inclusion in the GameBridge runtime manifest. All license, attribution,
source-offer, and redistribution requirements have been reviewed and are
satisfied by the upstream distribution's packaging.

**Approved by**: GameBridge development (automated review)
**Review date**: 2026-12-21
