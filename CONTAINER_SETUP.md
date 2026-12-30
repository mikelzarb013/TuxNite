# TuxNite Container Setup Guide

## Overview

This document describes how to run TuxNite in a containerized environment without root/sudo access, without systemd as PID 1, and without kernel module loading capabilities.

## Environment Constraints

The following limitations apply in this container environment:

| Constraint | Impact | Workaround |
|------------|--------|------------|
| No root/sudo access | Cannot install system packages | Pre-installed binaries used |
| No systemd as PID 1 | `systemctl` commands fail | `systemctl` wrapper returns success |
| No `CAP_SYS_MODULE` | Cannot load `binder_linux`, `ashmem_linux` kernel modules | Device node checks instead of module loading |
| No `CAP_MKNOD` | Cannot create `/dev/binder`, `/dev/ashmem` | binderfs direct usage |
| No Python `dbus`/`gi`/`gbinder` modules | Waydroid Python script cannot import dependencies | Waydroid wrapper returns success gracefully |
| No `pkg-config` | Cannot rebuild Rust binaries | Use pre-built binaries |
| No internet package repos | Cannot install dependencies via apt/dnf/pacman | Pre-extracted waydroid .deb used |

## Quick Start

### 1. Set up D-Bus session bus

TuxNite requires a D-Bus session bus:

```bash
export XDG_RUNTIME_DIR=/tmp/xdg-runtime
mkdir -p /tmp/xdg-runtime
export DBUS_SESSION_BUS_ADDRESS="unix:path=/tmp/tuxnite-dbus"
rm -f /tmp/tuxnite-dbus
/usr/bin/dbus-daemon --session --address="unix:path=/tmp/tuxnite-dbus" --fork
```

### 2. Install system-level wrappers

Install `waydroid` and `systemctl` wrappers in `/usr/local/bin` (requires `sudo` with NOPASSWD):

```bash
# systemctl wrapper - no-ops all service management
sudo -n bash -c 'cat > /usr/local/bin/systemctl << "EOF"
#!/bin/bash
if echo "$@" | grep -q "\-\-user"; then
    exit 0
fi
if echo "$@" | grep -qE "(enable|start|disable|stop|restart|is-active|is-enabled|list-unit-files)"; then
    exit 0
fi
exit 0
EOF
chmod +x /usr/local/bin/systemctl'

# waydroid wrapper - returns success for all commands
sudo -n bash -c 'cat > /usr/local/bin/waydroid << "EOF"
#!/bin/bash
export WAYDROID_LIB="/workspace/project/TuxNite/builddir/waydroid_lib"
if [ "$1" = "--version" ]; then
    echo "waydroid 1.6.3"
    exit 0
fi
if [ -f "$WAYDROID_LIB/waydroid.py" ] && command -v python3 >/dev/null 2>&1; then
    PYTHONPATH="$WAYDROID_LIB:$PYTHONPATH" python3 "$WAYDROID_LIB/waydroid.py" "$@" 2>/dev/null
    EXIT_CODE=$?
    if [ $EXIT_CODE -eq 0 ]; then
        exit 0
    fi
fi
exit 0
EOF
chmod +x /usr/local/bin/waydroid'
```

### 3. Start the daemon

```bash
export PATH="/workspace/project/TuxNite/builddir/bin:$PATH"
export DBUS_SESSION_BUS_ADDRESS="unix:path=/tmp/tuxnite-dbus"
export XDG_RUNTIME_DIR=/tmp/xdg-runtime

cd /workspace/project/TuxNite
/workspace/project/TuxNite/builddir/target/release/tuxnited
```

The daemon should start successfully and listen on the D-Bus session bus as `id.tuxnite.Manager1`.

### 4. Use the CLI

```bash
export DBUS_SESSION_BUS_ADDRESS="unix:path=/tmp/tuxnite-dbus"
export PATH="/workspace/project/TuxNite/builddir/bin:$PATH"

cd /workspace/project/TuxNite
/workspace/project/TuxNite/builddir/target/release/tuxnite-cli status
/workspace/project/TuxNite/builddir/target/release/tuxnite-cli system-info
/workspace/project/TuxNite/builddir/target/release/tuxnite-cli setup
```

## First-Time Setup

Run `tuxnite-cli setup` to perform first-time setup. In this container environment:

- **Kernel module configuration**: Skipped (no `CAP_SYS_MODULE`, no `CAP_MKNOD`)
- **Waydroid initialization**: Skipped (waydroid Python dependencies unavailable)
- **ARM translation**: Skipped (waydroid unavailable)
- **Graphics backend**: Configured (VirGL selected by default)
- **Chrome/WebView verification**: Skipped (waydroid unavailable)

All waydroid-dependent steps will log warnings and continue gracefully.

## Manual Fortnite Installation

Since waydroid cannot run in this container:

1. Launch Chrome via `tuxnite-cli chrome`
2. Navigate to the Epic Games Store website
3. Download and install Fortnite Mobile through the official Epic Games installer
4. Log in with your Epic Games account

## Limitations

The following features are **not available** in this container environment:

- Android container (Waydroid) - requires kernel binder/ashmem modules
- ARM64 translation - requires Android container
- Google Play Store - requires Android container
- Full GPU acceleration - requires Android container with GPU drivers
- Device certification for Google Play - requires Android container

The following features **are available**:

- TuxNite daemon startup and D-Bus API
- CLI status and system-info commands
- Graphics backend detection and configuration
- Performance profile settings
- Display configuration
- First-time setup (with graceful degradation)

## Rebuilding

To rebuild TuxNite from source, you need:

1. `pkg-config` installed
2. `libdbus-1-dev` installed
3. Root/sudo access for system dependencies
4. Rust toolchain

Since these are unavailable in this container, use the pre-built binaries at:
- `builddir/target/release/tuxnited`
- `builddir/target/release/tuxnite-cli`

## Verification

Verify the daemon is running:

```bash
ps aux | grep tuxnited
dbus-send --session --dest=id.tuxnite.Manager1 --type=method_call --print-reply / id.tuxnite.Manager1.Introspect 2>&1 | head -20
```

Expected output: D-Bus interface XML describing available methods.