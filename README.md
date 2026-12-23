# OpenVCP Installer

Native graphical installer for OpenVCP OS, built with Rust and Slint.

## Runtime

The ISO starts `openvcp-installer-gui` from the OpenVCP OS installation initramfs. The graphical runtime uses Slint's software renderer with the Winit X11 backend, Xorg and xinit. The normal installation path does not start a terminal wizard.

## Installation status

The graphical application provides the OpenVCP installation workflow and real disk discovery. The persistent installation backend is not yet connected. The final Install action therefore fails closed and reports that no disk was changed. The application does not advance through timed progress or claim that an installation completed.

Do not publish an ISO as installable until the backend performs and verifies the actual disk, root filesystem and bootloader operations.

## Build

```sh
cargo build --locked --release -p openvcp-installer-gui
cargo test --locked --workspace
cargo fmt --all -- --check
```

The runtime target is Alpine Linux x86_64 with musl and OpenRC. The ISO build pins this repository revision and includes the X11 runtime libraries and fonts required by the GUI.

## Licensing

The software is licensed under Apache-2.0. Third-party dependency licenses remain subject to their respective terms.
