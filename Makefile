SHELL := /bin/bash
CARGO ?= cargo
BIN ?= openvcp-installer-gui
DISPLAY ?= :99
XVFB_DISPLAY ?= :99

.PHONY: build test fmt clippy gui-preview gui-preview-real clean

build:
	$(CARGO) build --workspace

test:
	$(CARGO) test --workspace

fmt:
	$(CARGO) fmt --all

fmt-check:
	$(CARGO) fmt --all -- --check

clippy:
	$(CARGO) clippy --workspace --all-targets -- -D warnings

gui-preview:
	@mkdir -p screenshots
	@set -euo pipefail; \
	if [ -z "$${DISPLAY:-}" ] || ! xdpyinfo -display "$${DISPLAY}" >/dev/null 2>&1; then \
		Xvfb $(XVFB_DISPLAY) -screen 0 1400x900x24 >/tmp/openvcp-xvfb.log 2>&1 & \
		XVFB_PID=$$!; \
		export DISPLAY=$(XVFB_DISPLAY); \
		trap 'kill $$XVFB_PID 2>/dev/null || true' EXIT; \
		sleep 1; \
	fi; \
	SLINT_BACKEND=winit-software $(CARGO) run -p openvcp-installer-gui & \
	APP_PID=$$!; \
	trap 'kill $$APP_PID 2>/dev/null || true; kill $${XVFB_PID:-0} 2>/dev/null || true' EXIT; \
	sleep 4; \
	import -window root screenshots/installer-preview.png || true; \
	kill $$APP_PID 2>/dev/null || true; \
	wait $$APP_PID 2>/dev/null || true

gui-preview-real:
	SLINT_BACKEND=winit-software $(CARGO) run -p openvcp-installer-gui

clean:
	$(CARGO) clean
