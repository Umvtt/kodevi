# Third-party notices

Kodevi is MIT licensed. It bundles the following works under their own licenses.

| Part | Version | License | File |
| --- | --- | --- | --- |
| IBM Plex Sans (Regular, Medium, SemiBold) | 3.006 | SIL Open Font License 1.1 | `assets/fonts/OFL-IBMPlexSans.txt` |
| JetBrains Mono NL (Regular, Bold) | 2.242 | SIL Open Font License 1.1 | `assets/fonts/OFL-JetBrainsMono.txt` |
| Lucide icons | 1.89.0 | ISC | `assets/icons/LICENSE-lucide.txt` |
| Python (python-build-standalone build 20261211) | 3.15.3 | PSF License 2.0 | `python/licenses/LICENSE.cpython.txt` |
| Tcl/Tk (with Python, for `tkinter` and `turtle`) | 9.0 | Tcl/Tk License (BSD-style) | `python/licenses/LICENSE.tcl.txt` |
| OpenSSL (with Python) | 3 | Apache-2.0 | `python/licenses/LICENSE.openssl-3.txt` |
| SQLite (with Python) | 3 | Public domain | `python/licenses/LICENSE.sqlite.txt` |
| bzip2, expat, libffi, liblzma, mpdecimal, zlib, zlib-ng, zstd (with Python) | | BSD-style, MIT, zlib or public domain | `python/licenses/` |
| libtommath (with Tcl 9) | | Public domain (The Unlicense) | |

The `python` folder next to `kodevi.exe` is a trimmed copy of a
[python-build-standalone](https://github.com/astral-sh/python-build-standalone)
build. Its license texts are in `python/licenses` (in the source tree:
`runtime/licenses`).

In the installed Kodevi, the font and icon license texts are in the
`licenses` folder next to `kodevi.exe`.

The Rust libraries built into `kodevi.exe` are listed, with their versions
and licenses, in `THIRD_PARTY_RUST.md` (generated with `cargo xtask
notices`). All of them are under licenses that `deny.toml` allows: MIT,
Apache-2.0, BSD, ISC, Zlib, Unicode-3.0, BSL-1.0, CC0, CDLA-Permissive-2.0,
0BSD or the Unlicense. The table above is also shown inside the app, under
Ayarlar → Kodevi hakkında (read from this file when Kodevi is built).
