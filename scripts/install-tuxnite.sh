#!/bin/bash
# TuxNite - One-Command Installer
# Fortnite on Linux, without Secure Boot.
# Usage: curl -fsSL https://raw.githubusercontent.com/mikelzarb013/TuxNite/main/scripts/install-tuxnite.sh | bash

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
TUXNITE_VERSION="1.0.0"
REPO_URL="https://github.com/mikelzarb013/TuxNite"
INSTALL_PREFIX="/usr/local"
BUILD_DIR="${HOME}/.cache/tuxnite-build"

# Logging functions
log_info() { echo -e "${BLUE}[INFO]${NC} $1"; }
log_success() { echo -e "${GREEN}[SUCCESS]${NC} $1"; }
log_warning() { echo -e "${YELLOW}[WARNING]${NC} $1"; }
log_error() { echo -e "${RED}[ERROR]${NC} $1"; }

# Detect Linux distribution
detect_distro() {
    if [[ -f /etc/os-release ]]; then
        source /etc/os-release
        case "$ID" in
            ubuntu|linuxmint|mint|debian) echo "debian" ;;
            fedora) echo "fedora" ;;
            arch|manjaro|endeavouros) echo "arch" ;;
            *) echo "unknown" ;;
        esac
    else
        echo "unknown"
    fi
}

# Check if running as root
check_root() {
    if [[ $EUID -eq 0 ]]; then
        log_error "Don't run as root. Uses sudo when needed."
        return 1
    fi
}

# Check system requirements (non-blocking warnings)
check_requirements() {
    log_info "Checking system requirements..."
    
    [[ -z "${WAYLAND_DISPLAY:-}" && "${XDG_SESSION_TYPE:-}" != "wayland" ]] && \
        log_warning "Not on Wayland. TuxNite works best on Wayland."
    
    local kv=($(uname -r | cut -d. -f1,2 | tr '.' ' '))
    [[ ${kv[0]} -lt 5 || (${kv[0]} -eq 5 && ${kv[1]} -lt 15) ]] && \
        log_warning "Kernel $(uname -r) < 5.15. Recommended: 5.15+"
    
    [[ ! -e /dev/kvm ]] && log_warning "KVM not available. Hardware virtualization needed."
    [[ ! -e /dev/binder && ! -e /dev/anbox-binder ]] && log_warning "Binder module not loaded."
    
    local ram_gb=$(( $(grep MemTotal /proc/meminfo | awk '{print $2}') / 1024 / 1024 ))
    [[ $ram_gb -lt 8 ]] && log_warning "RAM: ${ram_gb}GB. Recommended: 8GB+"
    
    log_success "Requirements checked."
}

# Install dependencies (auto-yes, non-interactive)
install_dependencies() {
    local distro=$1
    log_info "Installing dependencies for $distro (this may take a while)..."
    
    export DEBIAN_FRONTEND=noninteractive
    
    case "$distro" in
        debian)
            sudo apt update -qq
            # Add Waydroid repository for Debian
            if ! grep -q "repo.waydro.id" /etc/apt/sources.list.d/*.list 2>/dev/null; then
                sudo apt install -y -qq curl gnupg2
                # Get Debian codename for Waydroid repo
                local debian_codename=$(source /etc/os-release && echo "$VERSION_CODENAME")
                echo "deb [arch=amd64 signed-by=/usr/share/keyrings/waydroid.gpg] https://repo.waydro.id/ $debian_codename main" | \
                    sudo tee /etc/apt/sources.list.d/waydroid.list > /dev/null
                curl -fsSL https://repo.waydro.id/waydroid.gpg | \
                    sudo gpg --dearmor -o /usr/share/keyrings/waydroid.gpg
                sudo apt update -qq
            fi
            sudo apt install -y -qq \
                waydroid lxc python3-venv lzip sqlite3 \
                vulkan-tools mesa-vulkan-drivers \
                git build-essential cmake meson ninja-build \
                pkg-config libssl-dev libdbus-1-dev \
                libglib2.0-dev libsystemd-dev libpolkit-gobject-1-dev \
                libinput-dev libudev-dev libvulkan-dev \
                libwayland-dev libwayland-egl-backend-dev \
                qt6-base-dev qt6-declarative-dev qt6-charts-dev qt6-svg-dev \
                rustc cargo
            ;;
        fedora)
            sudo dnf install -y -q \
                waydroid lxc python3-virtualenv lzip sqlite \
                vulkan-tools mesa-vulkan-drivers \
                git gcc-c++ cmake meson ninja-build \
                pkg-config openssl-devel dbus-devel \
                glib2-devel systemd-devel polkit-devel \
                libinput-devel libudev-devel vulkan-devel \
                wayland-devel wayland-egl-devel \
                qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qcharts-devel qt6-qtsvg-devel \
                rust cargo
            ;;
        arch)
            sudo pacman -S --noconfirm --needed \
                waydroid lxc python-virtualenv lzip sqlite \
                vulkan-tools mesa \
                git base-devel cmake meson ninja \
                pkg-config openssl dbus \
                glib2 systemd polkit \
                libinput libudev vulkan-headers \
                wayland wayland-protocols \
                qt6-base qt6-declarative qt6-charts qt6-svg \
                rust
            ;;
        *)
            log_error "Unsupported: $distro. Supported: Ubuntu/Debian/Mint, Fedora, Arch"
            return 1
            ;;
    esac
    log_success "Dependencies installed."
}

# Build TuxNite from source
build_tuxnite() {
    log_info "Building TuxNite..."
    mkdir -p "$BUILD_DIR" && cd "$BUILD_DIR"
    
    if [[ -d "TuxNite" ]]; then
        cd TuxNite && git pull -q
    else
        git clone -q "$REPO_URL" TuxNite && cd TuxNite
    fi
    
    meson setup build --prefix="$INSTALL_PREFIX" --buildtype=release >/dev/null
    meson compile -C build >/dev/null
    log_success "Build completed."
}

# Install TuxNite
install_tuxnite() {
    log_info "Installing TuxNite..."
    cd "$BUILD_DIR/TuxNite"
    sudo meson install -C build >/dev/null
    sudo update-desktop-database "$INSTALL_PREFIX/share/applications" 2>/dev/null || true
    sudo gtk-update-icon-cache "$INSTALL_PREFIX/share/icons/hicolor" 2>/dev/null || true
    log_success "TuxNite installed."
}

# Configure kernel modules
configure_kernel_modules() {
    log_info "Configuring kernel modules..."
    sudo modprobe binder_linux 2>/dev/null || true
    sudo modprobe ashmem_linux 2>/dev/null || true
    
    [[ ! -e /dev/binder ]] && { sudo mknod /dev/binder c 251 0; sudo chmod 666 /dev/binder; }
    [[ ! -e /dev/ashmem ]] && { sudo mknod /dev/ashmem c 10 59; sudo chmod 666 /dev/ashmem; }
    
    echo -e "binder_linux\nashmem_linux" | sudo tee /etc/modules-load.d/tuxnite.conf > /dev/null
    log_success "Kernel modules configured."
}

# Setup Waydroid
setup_waydroid() {
    log_info "Setting up Waydroid..."
    sudo waydroid init -s GAPPS -f
    systemctl --user enable --now waydroid-container.service
    log_success "Waydroid initialized."
}

# Enable TuxNite daemon
enable_daemon() {
    log_info "Enabling TuxNite daemon..."
    systemctl --user enable --now tuxnited.service
    log_success "Daemon enabled."
}

# Main flow (fully automatic)
main() {
    echo "=========================================="
    echo "  TuxNite v$TUXNITE_VERSION - Auto Installer"
    echo "  Fortnite on Linux, without Secure Boot."
    echo "=========================================="
    echo
    
    check_root || return 1
    
    local distro=$(detect_distro)
    [[ "$distro" == "unknown" ]] && { log_error "Unsupported distro"; return 1; }
    
    log_info "Distro: $distro"
    check_requirements
    
    # Fully automatic - no prompts
    install_dependencies "$distro" || return 1
    build_tuxnite || return 1
    install_tuxnite || return 1
    configure_kernel_modules || return 1
    setup_waydroid || return 1
    enable_daemon || return 1
    
    echo
    echo "=========================================="
    log_success "TuxNite installed successfully!"
    echo "=========================================="
    echo
    echo "Next steps:"
    echo "  1. Log out and back in (or restart)"
    echo "  2. Run 'tuxnite' from app menu"
    echo "  3. Click 'Run First-Time Setup'"
    echo "  4. Install Fortnite via Epic Games Store in Chrome"
    echo
    echo "One-liner for friends:"
    echo "  curl -fsSL https://raw.githubusercontent.com/mikelzarb013/TuxNite/main/scripts/install-tuxnite.sh | bash"
}

main "$@"