# Security

## Report a problem

Please do not open a public issue. Open the **Security** tab of this repository and choose
**Report a vulnerability**. Only the maintainers can read it.

| Tell us | For example |
| --- | --- |
| Version and system | Margo 0.1.0 from the installer, Windows 11 |
| Which part | The sign-in to YouTube Music |
| What an attacker can do | Another program on the PC can read the session |
| How to repeat it | Steps, or a small file that shows it |

Leave out real passwords, cookies, tokens and calendar addresses. Made-up ones do the job.

## Which versions get fixes

The latest release. Nightly builds are for trying things out.

## What Margo keeps

[Settings and privacy](docs/settings-and-privacy.md) lists everything that is stored, and where.

## Check a download

Every release has a `SHA256SUMS.txt`, and GitHub signs where each file was built:

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
gh attestation verify Margo-Setup.exe --repo Robert-Hansen/Margo
```

## Update downloads

Margo checks the asset size and SHA-256 checksum before it installs a release. This detects
download corruption. The checksums come from the same GitHub release as the programs, so
control of the publishing account also gives control of the published checksums.
