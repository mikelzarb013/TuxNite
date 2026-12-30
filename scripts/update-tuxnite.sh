#!/bin/bash
# TuxNite Update Script
# Usage: curl -fsSL https://raw.githubusercontent.com/mikelzarb013/TuxNite/main/scripts/update-tuxnite.sh | bash
# Or:    sudo bash -c "$(curl -fsSL https://raw.githubusercontent.com/mikelzarb013/TuxNite/main/scripts/update-tuxnite.sh)"

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

log_info() {
    echo -e "${BLUE}[INFO]${NC} $*"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $*"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $*"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $*"
}

# Detect installation directory
detect_install_dir() {
    local dirs=("/usr/local" "/usr" "$HOME/.local" "$HOME/TuxNite" "/opt/TuxNite")
    for dir in "${dirs[@]}"; do
        if [[ -f "$dir/bin/tuxnite" ]] || [[ -f "$dir/bin/tuxnited" ]] || [[ -f "$dir/bin/tuxnite-cli" ]]; then
            echo "$dir"
            return 0
        fi
    done
    return 1
}

# Check if running as root for system-wide install, re-exec with sudo if needed
ensure_root_if_needed() {
    local install_dir="$1"
    if [[ "$install_dir" == "/usr" ]] || [[ "$install_dir" == "/usr/local" ]] || [[ "$install_dir" == "/opt/TuxNite" ]]; then
        if [[ $EUID -ne 0 ]]; then
            log_info "System-wide installation detected. Re-running with sudo..."
            # When piped from curl, $0 is "bash", so we need to pass the script content via stdin
            exec sudo bash -c "$(curl -fsSL https://raw.githubusercontent.com/mikelzarb013/TuxNite/main/scripts/update-tuxnite.sh)"
        fi
    fi
}

# Find source directory
find_source_dir() {
    local install_dir="$1"
    local original_user="${SUDO_USER:-$USER}"
    local user_home="/home/$original_user"

    # If we're in the source dir already
    if [[ -f "Cargo.toml" ]] && [[ -f "meson.build" ]]; then
        echo "$(pwd)"
        return 0
    fi

    # Common source locations
    local candidates=(
        "$HOME/TuxNite"
        "$HOME/src/TuxNite"
        "$HOME/git/TuxNite"
        "$HOME/projects/TuxNite"
        "/opt/TuxNite"
        "$install_dir"
    )

    for dir in "${candidates[@]}"; do
        if [[ -f "$dir/Cargo.toml" ]] && [[ -f "$dir/meson.build" ]]; then
            echo "$dir"
            return 0
        fi
    done

    # Try to find any TuxNite source in user's home
    while IFS= read -r -d '' dir; do
        if [[ -f "$dir/Cargo.toml" ]] && [[ -f "$dir/meson.build" ]]; then
            echo "$dir"
            return 0
        fi
    done < <(find "$user_home" -maxdepth 3 -type d -name "TuxNite" -print0 2>/dev/null)

    return 1
}

# Main update function
main() {
    log_info "Starting TuxNite update..."

    # Detect installation
    INSTALL_DIR=$(detect_install_dir)
    if [[ -z "$INSTALL_DIR" ]]; then
        log_error "Could not detect TuxNite installation directory"
        log_error "Please specify manually or run from the TuxNite source directory"
        exit 1
    fi
    log_info "Found TuxNite installation at: $INSTALL_DIR"

    # Ensure root for system-wide installs (re-executes with sudo if needed)
    ensure_root_if_needed "$INSTALL_DIR"

    # Find source directory
    log_info "Looking for TuxNite source directory..."
    SRC_DIR=$(find_source_dir "$INSTALL_DIR")
    if [[ -z "$SRC_DIR" ]]; then
        log_error "Could not find TuxNite source directory"
        log_error "Checked common locations: ~/TuxNite, ~/src/TuxNite, ~/git/TuxNite, ~/projects/TuxNite, /opt/TuxNite"
        log_error "Please run from source directory or clone the repository first:"
        log_error "  git clone https://github.com/mikelzarb013/TuxNite.git ~/TuxNite"
        exit 1
    fi

    log_info "Using source directory: $SRC_DIR"

    cd "$SRC_DIR"

    # Stop the service
    log_info "Stopping tuxnited service..."
    systemctl --user stop tuxnited.service 2>/dev/null || true
    sleep 2

    # Pull latest changes
    log_info "Pulling latest changes from GitHub..."
    git fetch origin main
    git pull origin main

    # Check if submodules need update
    if [[ -f ".gitmodules" ]]; then
        git submodule update --init --recursive
    fi

    # Rebuild Rust components
    log_info "Rebuilding Rust components..."
    cargo build --workspace --release

    # Rebuild Qt GUI
    if [[ -f "meson.build" ]]; then
        log_info "Rebuilding Qt GUI..."
        meson compile -C build
    fi

    # Reinstall
    log_info "Reinstalling binaries..."
    if [[ -f "meson.build" ]]; then
        if [[ "$INSTALL_DIR" == "/usr" ]] || [[ "$INSTALL_DIR" == "/usr/local" ]] || [[ "$INSTALL_DIR" == "/opt/TuxNite" ]]; then
            sudo meson install -C build
        else
            meson install -C build
        fi
    else
        # Manual install fallback
        if [[ "$INSTALL_DIR" == "/usr" ]] || [[ "$INSTALL_DIR" == "/usr/local" ]] || [[ "$INSTALL_DIR" == "/opt/TuxNite" ]]; then
            sudo install -Dm755 target/release/tuxnited "$INSTALL_DIR/bin/tuxnited"
            sudo install -Dm755 target/release/tuxnite-cli "$INSTALL_DIR/bin/tuxnite-cli"
            if [[ -f "builddir/tuxnite" ]]; then
                sudo install -Dm755 builddir/tuxnite "$INSTALL_DIR/bin/tuxnite"
            fi
        else
            install -Dm755 target/release/tuxnited "$INSTALL_DIR/bin/tuxnited"
            install -Dm755 target/release/tuxnite-cli "$INSTALL_DIR/bin/tuxnite-cli"
            if [[ -f "builddir/tuxnite" ]]; then
                install -Dm755 builddir/tuxnite "$INSTALL_DIR/bin/tuxnite"
            fi
        fi
    fi

    # Update systemd service
    if [[ -f "dist/tuxnited.service" ]]; then
        log_info "Updating systemd service..."
        if [[ "$INSTALL_DIR" == "/usr" ]] || [[ "$INSTALL_DIR" == "/usr/local" ]] || [[ "$INSTALL_DIR" == "/opt/TuxNite" ]]; then
            sudo install -Dm644 dist/tuxnited.service /etc/systemd/user/tuxnited.service
        else
            install -Dm644 dist/tuxnited.service "$HOME/.config/systemd/user/tuxnited.service"
        fi
    fi

    # Reload systemd
    systemctl --user daemon-reload

    # Restart service
    log_info "Restarting tuxnited service..."
    systemctl --user enable --now tuxnited.service

    log_success "TuxNite updated successfully!"
    log_info "Your configuration and Android container data are preserved."
    log_info "Run 'tuxnite --version' to verify the update"
}

# Handle being piped from curl or sourced
# BASH_SOURCE is not set when piped from curl, so we check if we're being sourced
if [[ "${BASH_SOURCE[0]:-}" == "${0}" ]] || [[ -z "${BASH_SOURCE[0]:-}" ]]; then
    main "$@"
fi
