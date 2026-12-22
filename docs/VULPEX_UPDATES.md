# Vulpex updates

How a Vulpex tester gets a new version without Forgejo being reachable from
outside the LAN. Forgejo stays the source of truth for the code; only built,
signed release files are published, on `releases.krssystems.xyz`.

## How it works

The viewer's updater (`crates/aurora-updater`, switched on by
`vulpex_brand::updates`) is Aurora's, pointed at Vulpex's host:

1. It reads `https://releases.krssystems.xyz/vulpex/releases.json`, a list in
   the shape of GitHub's release list (`tag_name`, `prerelease`, `assets`).
2. For the newest tag above the running version it downloads
   `Vulpex-<tag>-windows-x64.zip.sha256` and its `.sig`, and checks the
   Ed25519 signature against `RELEASE_KEYS` (`signature.rs`).
3. It downloads the zip, checks it against that signed SHA-256, and installs
   it with the existing install/restart logic.

A release that is not signed with Vulpex's key is skipped, whoever serves it.
A hijacked host or tunnel can therefore delay an update, never push one. The
feed and packages are accepted from `releases.krssystems.xyz` only. The
check sends a plain GET: no identifier, no telemetry, nothing to the grid.
The optional media and FFmpeg packs still come from Aurora's pack releases,
pinned by hash in the viewer.

## One-time setup

1. **Signing key** (yours, on your PC; the private key never goes in chat or
   the repository):
   `./scripts/vulpex-release-keygen.ps1`, then commit the `signature.rs`
   change it makes. Back the `.pem` up offline.
2. **Homelab**: create `/srv/vulpex-releases/vulpex/`, serve it read-only with
   Caddy, behind a `cloudflared` named tunnel (DNS is already on Cloudflare; no port
   forward). Do not add Forgejo to the tunnel.

## Releasing

```powershell
git tag -a v0.1.0 -m "Vulpex 0.1.0"
cargo build --release          # from the tag: the exe's version must equal it
./scripts/vulpex-publish.ps1 -Tag v0.1.0 -Exe target\release\vulpex.exe -Dest \\homelab\vulpex-releases\vulpex
```

`-Stage` prepares everything in `.scratch/publish/<tag>` instead, to copy by
hand. The feed is written last, so a half-copied release is never offered.
Tags with a `-` (`v0.2.0-beta.1`) are pre-releases, offered to the beta
channel only.

## Limits

- The zip is not Authenticode-signed: Windows SmartScreen may warn on a
  manual first download ("More info", "Run anyway"). The updater's own
  downloads are checked by the signature above.
- If the homelab is down, updates pause; installed viewers keep working.
- Installer (`setup.exe`) is not built yet; the first install is the zip.
