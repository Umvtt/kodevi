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

The Rust libraries Kodevi is built from are all under licenses that
`deny.toml` allows (MIT, Apache-2.0, BSD, ISC, Zlib and similar). The
table above is also shown inside the app, under Ayarlar → Kodevi hakkında
(read from this file when Kodevi is built). A full, generated list of the
Rust libraries (with `cargo about`) is not made yet.
