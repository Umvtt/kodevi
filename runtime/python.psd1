# The Python that ships with Kodevi (D-037). Changing the version means
# changing all four values: a download whose SHA-256 differs fails the build.
# Source: https://github.com/astral-sh/python-build-standalone (release tag
# = Build), checked against that release's SHA256SUMS.
@{
    Version = '3.15.3'
    Build   = '20261211'
    File    = 'cpython-3.15.3+20261211-x86_64-pc-windows-msvc-install_only_stripped.tar.gz'
    Sha256  = 'd6205403f8dff62c5351d99dc6dbd799e5a12032d8e7c93ab25f9e1b267f93c4'
}
