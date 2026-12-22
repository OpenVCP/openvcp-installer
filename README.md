# OpenVCP Installer

Native graphical installer for OpenVCP OS (Alpine Linux target), built with Rust + Slint.

![OpenVCP Installer Boot Screen](screenshots/screen-boot.png)
*Boot screen with official OpenVCP logo and 5 boot options*

## Status

- **GUI implemented** with full 12-step wizard workflow
- **Visual layout** aligned to `OpenVCP-Installer-Preview.html` reference
- **Palette**: bg `#152630`, surface `#1b2f3a`, border `#35515e`, primary `#4aaed9`, accent `#05c5ed`, text `#dbe8ef`, secondary `#97b1bf`
- **Official OpenVCP logo** embedded and displayed on boot screen
- **No destructive disk operations** in preview mode (real installation available via OpenVCP OS live ISO)

## Wizard Steps (12 total)

| Step | Title | Key Content |
|------|-------|-------------|
| Boot | Boot Screen | Logo + 5 boot options (Install, Safe Mode, Diagnostics, Recovery, Local Disk) |
| 0 | Welcome | Boot mode selector, welcome text |
| 1 | License | "Accept demo terms" dropdown (No/Yes) |
| 2 | Hardware | [OK] checks for CPU, memory, disk, network, media |
| 3 | Storage | Disk selection (/dev/vda/vdb), Filesystem (ext4/XFS) |
| 4 | Regional | Country, Time zone, Keyboard |
| 5 | Administrator | Username, password (min 8 chars, confirmation) |
| 6 | Network | Interface, hostname, Static/DHCP, IP/Gateway/DNS |
| 7 | Deployment | Standalone / Create cluster / Join cluster |
| 8 | Cluster Configuration | Cluster membership setup |
| 9 | Review | Summary table, "Confirm simulation" |
| 10 | Installation Progress | Progress bar auto-ticks 0→100% (2%/140ms), task list |
| 11 | Completed | "All simulated tasks completed. No changes were made." |

## Screenshots

Boot sequence and all wizard steps captured from real Slint application execution:

![Boot Screen](screenshots/screen-boot.png)
![Step 0: Welcome](screenshots/screen-step-0.png)
![Step 1: License](screenshots/screen-step-1.png)
![Step 2: Hardware](screenshots/screen-step-2.png)
![Step 3: Storage](screenshots/screen-step-3.png)
![Step 4: Regional](screenshots/screen-step-4.png)
![Step 5: Administrator](screenshots/screen-step-5.png)
![Step 6: Network](screenshots/screen-step-6.png)
![Step 7: Deployment](screenshots/screen-step-7.png)
![Step 8: Cluster Configuration](screenshots/screen-step-8.png)
![Step 9: Review](screenshots/screen-step-9.png)
![Step 10: Installation Progress](screenshots/screen-step-10.png)
![Step 11: Completed](screenshots/screen-step-11-complete.png)

## Build & Test

```bash
make build    # compiles the Rust + Slint workspace
make test     # runs cargo test (preview mode: 0 tests)
make fmt      # cargo fmt --all
make fmt-check # cargo fmt --all -- --check
make clippy   # cargo clippy --workspace --all-targets -- -D warnings (only cosmetic warning)
```

## Run GUI

```bash
make gui-preview-real   # launches on DISPLAY=:99 with SLINT_BACKEND=winit-software
make gui-preview        # auto-captures 12 Xvfb screenshots to screenshots/
```

## CI/CD (GitHub Actions)

Workflows are placed in `.github/workflows/`:

- **`ci.yml`** — runs on every push/PR:
  - `cargo fmt --check`
  - `cargo clippy -- -D warnings`
  - `cargo test`
  - `make build`
  
- **`release.yml`** — on tags `v*:
  - `cargo build --release`
  - uploads `openvcp-installer-gui` binary as release asset
  - generates SHA256 checksums

- **`screenshot.yml`** — on push to `main`:
  - builds the app
  - runs `make gui-preview` in Xvfb
  - commits/screenshots to `screenshots/` folder (automated visual regression)

## Repository Layout

```
openvcp-installer/
├── .gitignore          # ignores /target/, /screenshots/*.png, /openvcp/, .env
├── Cargo.toml          # workspace root
├── Makefile            # build, test, fmt, clippy, gui-preview-real, gui-preview
├── README.md           # this file
├── crates/
│   └── openvcp-installer-gui/   # the Slint + Rust GUI crate
│       ├── Cargo.toml
│       ├── build.rs
│       ├── src/main.rs
│       └── ui/
│           ├── app.slint
│           └── theme.slint
├── openvcp/            # cloned OpenVCP org repo (reference, not versioned)
├── openvcp-references/ # Proxmox installer + OpenVCP-Installer-Preview.html
└── screenshots/        # real captures from Slint application (PNG)
```

## Development

- Host: Rocky Linux 9.4
- Target runtime: Alpine Linux + Xorg + Xinit + Openbox (live environment)
- Slint backend: `winit-software` + `renderer-software` (no GPU dependency)
- Rust 1.89.0 compatible (Slint pinned to 1.8.0)
- Preview mode keeps state in memory, no disk writes
- Real installation available via `openvcp-source/` live ISO build

## License

Apache-2.0 (see LICENSE file in root)
