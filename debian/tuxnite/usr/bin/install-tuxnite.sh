#!/bin/bash
# TuxNite Installation Script
# Supports: Ubuntu, Debian, Linux Mint, Fedora, Arch Linux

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
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Detect Linux distribution
detect_distro() {
    if [[ -f /etc/os-release ]]; then
        source /etc/os-release
        case "$ID" in
            ubuntu|linuxmint|mint|debian)
                echo "debian"
                ;;
            fedora)
                echo "fedora"
                ;;
            arch|manjaro|endeavouros)
                echo "arch"
                ;;
            *)
                echo "unknown"
                ;;
        esac
    else
        echo "unknown"
    fi
}

# Check if running as root
check_root() {
    if [[ $EUID -eq 0 ]]; then
        log_error "Do not run this script as root. It will use sudo when needed."
        exit 1
    fi
}

# Check system requirements
check_requirements() {
    log_info "Checking system requirements..."
    
    # Check Wayland
    if [[ -z "$WAYLAND_DISPLAY" && "$XDG_SESSION_TYPE" != "wayland" ]]; then
        log_warning "Not running on Wayland. TuxNite requires Wayland for optimal performance."
        read -p "Continue anyway? (y/N) " -n 1 -r
        echo
        if [[ ! $REPLY =~ ^[Yy]$ ]]; then
            exit 1
        fi
    fi
    
    # Check kernel version
    local kernel_version=$(uname -r | cut -d. -f1,2)
    local major=$(echo $kernel_version | cut -d. -f1)
    local minor=$(echo $kernel_version | cut -d. -f2)
    if [[ $major -lt 5 ]] || [[ $major -eq 5 && $minor -lt 15 ]]; then
        log_warning "Kernel version $kernel_version detected. Recommended: 5.15+"
    fi
    
    # Check KVM
    if [[ ! -e /dev/kvm ]]; then
        log_warning "/dev/kvm not found. Hardware virtualization may not be available."
    fi
    
    # Check binder/ashmem
    if [[ ! -e /dev/binder && ! -e /dev/anbox-binder ]]; then
        log_warning "Binder kernel module not loaded. Will attempt to load during setup."
    fi
    
    # Check RAM
    local total_ram_kb=$(grep MemTotal /proc/meminfo | awk '{print $2}')
    local total_ram_gb=$((total_ram_kb / 1024 / 1024))
    if [[ $total_ram_gb -lt 8 ]]; then
        log_warning "System RAM: ${total_ram_gb}GB. Recommended: 8GB+ for gaming."
    fi
    
    log_success "System requirements check completed."
}

# Install dependencies
install_dependencies() {
    local distro=$1
    log_info "Installing dependencies for $distro..."
    
    case "$distro" in
        debian)
            sudo apt update
            sudo apt install -y \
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
            sudo dnf install -y \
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
            sudo pacman -S --noconfirm \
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
            log_error "Unsupported distribution: $distro"
            exit 1
            ;;
    esac
    
    log_success "Dependencies installed."
}

# Build TuxNite
build_tuxnite() {
    log_info "Building TuxNite..."
    
    mkdir -p "$BUILD_DIR"
    cd "$BUILD_DIR"
    
    # Clone or update repository
    if [[ -d "TuxNite" ]]; then
        log_info "Updating existing repository..."
        cd TuxNite
        git pull
    else
        log_info "Cloning TuxNite repository..."
        git clone "$REPO_URL" TuxNite
        cd TuxNite
    fi
    
    # Build with Meson
    meson setup build --prefix="$INSTALL_PREFIX" --buildtype=release
    meson compile -C build
    
    log_success "Build completed."
}

# Install TuxNite
install_tuxnite() {
    log_info "Installing TuxNite to $INSTALL_PREFIX..."
    
    cd "$BUILD_DIR/TuxNite"
    sudo meson install -C build
    
    # Update desktop database
    sudo update-desktop-database "$INSTALL_PREFIX/share/applications" 2>/dev/null || true
    sudo gtk-update-icon-cache "$INSTALL_PREFIX/share/icons/hicolor" 2>/dev/null || true
    
    log_success "TuxNite installed."
}

# Configure kernel modules
configure_kernel_modules() {
    log_info "Configuring kernel modules..."
    
    # Load binder and ashmem modules
    sudo modprobe binder_linux 2>/dev/null || true
    sudo modprobe ashmem_linux 2>/dev/null || true
    
    # Create device nodes if they don't exist
    if [[ ! -e /dev/binder ]]; then
        sudo mknod /dev/binder c 251 0
        sudo chmod 666 /dev/binder
    fi
    
    if [[ ! -e /dev/ashmem ]]; then
        sudo mknod /dev/ashmem c 10 59
        sudo chmod 666 /dev/ashmem
    fi
    
    # Create modules-load.d entry for persistence
    echo -e "binder_linux\nashmem_linux" | sudo tee /etc/modules-load.d/tuxnite.conf > /dev/null
    
    log_success "Kernel modules configured."
}

# Setup Waydroid
setup_waydroid() {
    log_info "Setting up Waydroid..."
    
    # Initialize Waydroid with GAPPS
    sudo waydroid init -s GAPPS -f
    
    # Start container service
    systemctl --user enable --now waydroid-container.service
    
    log_success "Waydroid initialized."
}

# Enable TuxNite daemon
enable_daemon() {
    log_info "Enabling TuxNite daemon..."
    
    systemctl --user enable --now tuxnited.service
    
    log_success "TuxNite daemon enabled."
}

# Main installation flow
main() {
    echo "=========================================="
    echo "  TuxNite Installation Script v$TUXNITE_VERSION"
    echo "  Linux Android Gaming Emulator"
    echo "=========================================="
    echo
    
    check_root
    
    local distro=$(detect_distro)
    if [[ "$distro" == "unknown" ]]; then
        log_error "Could not detect supported Linux distribution."
        log_info "Supported: Ubuntu, Debian, Linux Mint, Fedora, Arch Linux"
        exit 1
    fi
    
    log_info "Detected distribution: $distro"
    
    check_requirements
    
    read -p "Install dependencies and build TuxNite? (y/N) " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        exit 0
    fi
    
    install_dependencies "$distro"
    build_tuxnite
    install_tuxnite
    configure_kernel_modules
    setup_waydroid
    enable_daemon
    
    echo
    echo "=========================================="
    log_success "TuxNite installation completed!"
    echo "=========================================="
    echo
    echo "Next steps:"
    echo "  1. Log out and log back in (or restart) to ensure all services start"
    echo "  2. Run 'tuxnite' from your application menu"
    echo "  3. Click 'Run First-Time Setup' in the dashboard"
    echo "  4. Follow the guided setup to configure ARM translation, GPU, and Google Play"
    echo "  5. Install Fortnite via the Epic Games Store in Chrome"
    echo
    echo "For troubleshooting, see: https://github.com/mikelzarb013/TuxNite/issues"
}

# Run main
main "$@"