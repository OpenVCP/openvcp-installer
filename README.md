# OpenVCP Installer

Native graphical installer for OpenVCP OS (Alpine Linux target), built with Rust + Slint.

## Status
- Preview GUI implemented (no destructive disk operations).
- Visual/layout aligned to `OpenVCP-Installer-Preview.html` reference (OpenVCP palette, logo, wizard flow).
- Wizard state is kept in memory.

## Build / Test
```bash
make build
make test
make fmt
make clippy
```

## Run GUI (preview)
```bash
make gui-preview-real
```

## Headless screenshot capture (Xvfb)
```bash
make gui-preview
```

Screenshots are saved to `screenshots/`.

## Notes
- Host used for development: Rocky Linux.
- Target runtime: Alpine Linux + Xorg + Xinit + Openbox (live environment), with Slint software renderer.
- No real disk writes are performed in preview mode.
