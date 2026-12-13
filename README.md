# TuxNite

**Fortnite on Linux, without Secure Boot.**

A Linux-native Android gaming emulator optimized for Fortnite Mobile with ARM64 compatibility, hardware GPU acceleration, custom resolutions, and high-refresh-rate support.

![Status](https://img.shields.io/badge/status-early--development-orange)
![License](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)
![Rust](https://img.shields.io/badge/rust-1.75+-orange)
![Qt](https://img.shields.io/badge/Qt-6.6+-green)

## Overview

TuxNite is a **complete Linux desktop application** that provides a dedicated Android gaming environment. Unlike traditional Android emulators, TuxNite uses **Waydroid's LXC container technology** for near-native performance, combined with ARM64 translation layers and hardware GPU acceleration.

### Key Features

- 🎮 **Fortnite Mobile Ready** - Preconfigured for Epic Games Store installation and updates
- ⚡ **ARM64 Translation** - libndk/libhoudini for running ARM64 games on x86_64
- 🎨 **Hardware GPU Acceleration** - Vulkan (Venus), OpenGL (VirGL), ANGLE support
- 📺 **Custom Resolutions** - 720p to 4K, ultrawide, custom aspect ratios
- 🔄 **High Refresh Rates** - 60Hz to 360Hz+, uncapped FPS mode
- 🎯 **Low-Latency Input** - Keyboard/mouse mapping with unbounded FPS aim
- 🎛️ **Gamepad Support** - Controller passthrough
- 📊 **Real-time Monitoring** - FPS, frame times, CPU/GPU/RAM usage
- ⚙️ **Performance Presets** - Maximum, Balanced, Compatibility, Custom
- 🔧 **Automated Setup** - One-click hardware detection and configuration
- 🛡️ **Security Focused** - No debugging, minimal attack surface

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    TuxNite Desktop App (Qt 6)               │
│  Dashboard │ Display │ Performance │ Android │ Monitoring   │
└──────────────────────────┬──────────────────────────────────┘
                           │ D-Bus
┌──────────────────────────▼──────────────────────────────────┐
│                   TuxNite Daemon (Rust)                      │
│  Virtualization │ ARM Translation │ Graphics │ Performance  │
│  Display/FPS    │ Input           │ Google Play │ Fortnite   │
│  Chrome/WebView │ Setup           │ Monitoring  │ Health     │
└──────────────────────────┬──────────────────────────────────┘
                           │ System Calls
┌──────────────────────────▼──────────────────────────────────┐
│                      Host Linux System                        │
│  Waydroid (LXC) │ libndk/libhoudini │ Mesa Venus/VirGL/ANGLE │
│  Kernel (binder, ashmem) │ GPU Drivers (AMD/Intel/NVIDIA)    │
│  Wayland Compositor      │ Input Subsystem                   │
└─────────────────────────────────────────────────────────────┘
```

## Requirements

### Hardware
- **CPU**: x86_64 with virtualization support (KVM)
- **RAM**: 8 GB minimum (16 GB recommended)
- **GPU**:
  - AMD (RADV) - Best support via Venus/Vulkan
  - Intel (ANV) - Good support via Venus/Vulkan
  - NVIDIA - ANGLE over Venus or SwiftShader fallback
- **Display**: Wayland compositor (KWin, GNOME, Hyprland, sway)

### Software
- **OS**: Ubuntu 22.04+, Debian 12+, Linux Mint 21+, Fedora 38+, Arch Linux
- **Kernel**: 5.15+ (6.1+ LTS recommended)
- **Wayland Session**: Required
- **Dependencies**: Installed automatically by setup script

## Installation

### Quick Install (Recommended)

```bash
# One command install - fully automatic
curl -fsSL https://raw.githubusercontent.com/mikelzarb013/TuxNite/main/scripts/install-tuxnite.sh | bash
```

### Uninstall

```bash
# If installed via quick install script
curl -fsSL https://raw.githubusercontent.com/mikelzarb013/TuxNite/main/scripts/uninstall-tuxnite.sh | bash

# Or manually if installed via meson
sudo meson install -C build --uninstall
# Or if installed to /usr/local
sudo rm -f /usr/local/bin/tuxnited /usr/local/bin/tuxnite-cli /usr/local/bin/tuxnite
sudo rm -f /usr/local/share/dbus-1/services/id.tuxnite.Manager1.service
sudo rm -f /usr/local/share/dbus-1/system.d/tuxnite.conf
sudo rm -f /usr/local/share/applications/tuxnite.desktop
sudo rm -rf /usr/local/share/tuxnite
sudo rm -rf /usr/local/lib/tuxnite
systemctl --user disable --now tuxnited.service 2>/dev/null
```

### Update TuxNite

```bash
# Quick update - pulls latest changes and rebuilds
curl -fsSL https://raw.githubusercontent.com/mikelzarb013/TuxNite/main/scripts/update-tuxnite.sh | bash
```

**What the update script does:**
1. Stops the tuxnited service
2. Pulls latest changes from GitHub
3. Rebuilds Rust components (cargo build --release)
4. Rebuilds Qt GUI (meson compile)
5. Reinstalls binaries and systemd service
6. Restarts the service
7. Preserves your configuration and Android container data

### Manual Build

```bash
# Install dependencies (Ubuntu/Debian/Mint)
sudo apt update && sudo apt install -y \
    waydroid lxc python3-venv lzip sqlite3 \
    vulkan-tools mesa-vulkan-drivers \
    git build-essential cmake meson ninja-build \
    pkg-config libssl-dev libdbus-1-dev \
    libglib2.0-dev libsystemd-dev libpolkit-gobject-1-dev \
    libinput-dev libudev-dev libvulkan-dev \
    libwayland-dev libwayland-egl-backend-dev \
    qt6-base-dev qt6-declarative-dev qt6-charts-dev qt6-svg-dev \
    rustc cargo

# Clone and build
git clone https://github.com/mikelzarb013/TuxNite.git
cd TuxNite
meson setup build --prefix=/usr/local --buildtype=release
meson compile -C build
sudo meson install -C build

# Enable services
systemctl --user enable --now tuxnited.service
```

### Manual Update (if built from source)

```bash
cd /path/to/TuxNite
git pull origin main
cargo build --workspace --release
meson compile -C build
sudo meson install -C build
systemctl --user restart tuxnited.service
```

## First-Time Setup

1. Launch TuxNite from your application menu
2. Click **"Run First-Time Setup"** on the dashboard
3. TuxNite will automatically:
   - Detect your hardware (CPU, GPU, RAM)
   - Install required dependencies
   - Configure kernel modules (binder, ashmem)
   - Initialize Waydroid with Google Play (GAPPS)
   - Install ARM64 translation (libndk/libhoudini)
   - Configure optimal graphics backend
   - Guide you through Google Play device certification
   - Verify Chrome and WebView installation

4. After setup, click **"Launch Fortnite"** to install via Epic Games Store

## Usage

### Dashboard
- **Start/Stop/Restart Android** - One-click container management
- **Launch Fortnite** - Starts Android (if needed) and launches game
- **Launch Chrome** - Opens Chrome for Epic Games login
- **Open Play Store** - Access Google Play Store
- **Performance Profile** - Switch between Maximum/Balanced/Compatibility
- **Graphics Backend** - Shows active GPU acceleration method

### Display Settings
- Resolution presets (720p, 1080p, 1440p, 4K, Ultrawide)
- Custom resolution/aspect ratio
- Refresh rate selection
- FPS limit (0 = uncapped)
- VSync toggle
- Display mode (Fullscreen/Borderless/Windowed)

### Performance Settings
- **Presets**: Maximum Performance / Balanced / Compatibility / Custom
- CPU cores, governor, EPP
- RAM allocation
- GPU backend selection
- ARM translation backend
- Background app limits

### Monitoring
- Real-time charts: FPS, CPU%, GPU%, RAM
- Frame time percentiles (p50, p99, worst)
- Jank percentage
- Temperature monitoring (where available)
- Export to CSV/JSON

## Fortnite Installation

1. Click **"Launch Fortnite"** → Opens Chrome to Epic Games Store
2. Log into your Epic Games account
3. Download and install Fortnite
4. Game appears on Android home screen
5. Future launches: Click **"Launch Fortnite"** directly

### Updates
- Automatic update checking (configurable interval)
- Manual check via **"Check Updates"** button
- Guides you through official Epic Games update process
- Preserves game data across updates

## Input Configuration

### Keyboard/Mouse Mapping
- Per-game TOML profiles in `~/.local/share/tuxnite/profiles/`
- Virtual joystick (WASD) + unbounded aim (mouse)
- Sensitivity, acceleration, custom key bindings
- Profile editor: `tuxnite-cli profile edit <game>`

### Controller Support
- Automatic detection (Xbox, PS, generic)
- Button mapping via profiles
- Passthrough mode for native Android controller support

## Distribution Support

| Distribution | Package Manager | Status |
|-------------|-----------------|--------|
| Ubuntu 22.04+ | apt / PPA | ✅ Supported |
| Debian 12+ | apt | ✅ Supported |
| Linux Mint 21+ | apt | ✅ Supported |
| Fedora 38+ | dnf / COPR | ✅ Supported |
| Arch Linux | pacman / AUR | ✅ Supported |
| Others | AppImage / Flatpak | 🔄 Planned |

## Configuration

User config: `~/.config/tuxnite/tuxnite.toml`

```toml
[display]
width = 1920
height = 1080
refresh_rate = 144
fps_limit = 0        # 0 = uncapped
vsync = false
mode = "fullscreen"

[performance]
profile = "balanced" # maximum, balanced, compatibility, custom
cpu_cores = 0        # 0 = auto
ram_mb = 0           # 0 = auto

[arm_translation]
prefer_libndk = true # false = prefer libhoudini on Intel
```

## Troubleshooting

### Common Issues

**Waydroid won't start**
- Ensure you're on Wayland: `echo $WAYLAND_DISPLAY`
- Check kernel modules: `lsmod | grep -E "binder|ashmem"`
- Re-run first-time setup

**ARM games crash**
- Verify translation: `waydroid prop get ro.dalvik.vm.native.bridge`
- Should show `libndk_translation.so` or `libhoudini.so`
- Try switching translation backend in Performance settings

**Low FPS / No GPU acceleration**
- Check graphics backend in Dashboard
- AMD/Intel: Should show "Venus" or "VirGL"
- NVIDIA: Should show "ANGLE" or "SwiftShader"
- Verify Vulkan: `vulkaninfo --summary`

**Google Play not certified**
- Run certification from Android Settings page
- Or use MicroG fallback (limited Play Integrity)

**Fortnite anti-cheat blocks**
- TuxNite does NOT bypass anti-cheat
- If blocked, check Play Integrity status
- Report issue with exact error message

### Logs
- Daemon logs: `journalctl --user -u tuxnited -f`
- Waydroid logs: `waydroid log`
- TuxNite log: `~/.local/share/tuxnite/tuxnite.log`

## Development

### Building from Source

```bash
# Rust components
cargo build --workspace --release

# Qt GUI
meson setup build --buildtype=release
meson compile -C build

# Run tests
cargo test --workspace
meson test -C build
```

### Project Structure

```
tuxnite/
├── src/
│   ├── shared/          # Shared types, D-Bus, config
│   ├── daemon/          # tuxnited (Rust)
│   │   ├── manager/     # Core manager
│   │   ├── virtualization/
│   │   ├── arm_translation/
│   │   ├── graphics/
│   │   ├── display/
│   │   ├── performance/
│   │   ├── input/
│   │   ├── google_play/
│   │   ├── fortnite/
│   │   ├── chrome/
│   │   ├── setup/
│   │   ├── monitoring/
│   │   └── health/
│   ├── cli/             # tuxnite-cli (Rust)
│   └── gui/             # tuxnite (Qt 6 C++)
│       ├── pages/       # Settings pages
│       ├── widgets/     # Custom widgets
│       ├── dbus/        # D-Bus client
│       └── config/      # Config management
├── dist/                # Systemd, D-Bus, desktop files
├── scripts/             # Install, benchmark, icon generation
├── assets/              # Icons, themes
└── tests/               # Integration tests
```

### Contributing

1. Fork the repository
2. Create a feature branch
3. Follow conventional commits
4. Run tests: `cargo test && meson test -C build`
5. Submit PR

## License

GPL-3.0-or-later - See [LICENSE](LICENSE) for details.

## Credits

TuxNite builds on excellent open-source projects:

- **Waydroid** - Android container technology
- **Mesa/Venus/VirGL** - GPU acceleration
- **libndk/libhoudini** - ARM64 translation
- **liwinux** - Gaming optimizations reference
- **waydroid_script** - GApps/translation automation
- **Qt 6** - Desktop framework

## Disclaimer

TuxNite is an open-source project for educational and personal use. It does not:
- Bundle copyrighted Fortnite APKs or game assets
- Bypass anti-cheat, Play Integrity, or security measures
- Redistribute proprietary Google applications (GApps)
- Guarantee Fortnite compatibility (depends on Epic/Google policies)

Fortnite® is a trademark of Epic Games, Inc. Google Play® is a trademark of Google LLC. This project is not affiliated with Epic Games or Google.

## Links

- **Repository**: https://github.com/mikelzarb013/TuxNite
- **Issues**: https://github.com/mikelzarb013/TuxNite/issues
- **Discussions**: https://github.com/mikelzarb013/TuxNite/discussions
