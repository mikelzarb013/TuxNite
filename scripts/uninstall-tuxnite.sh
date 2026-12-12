#!/bin/bash
# TuxNite Uninstallation Script
# Usage: curl -fsSL https://raw.githubusercontent.com/mikelzarb013/TuxNite/main/scripts/uninstall-tuxnite.sh | bash
#        curl -fsSL ... | bash -s -- -y    # Non-interactive mode

set -euo pipefail

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

log_info() { echo -e "${BLUE}[INFO]${NC} $1"; }
log_success() { echo -e "${GREEN}[SUCCESS]${NC} $1"; }
log_warning() { echo -e "${YELLOW}[WARNING]${NC} $1"; }
log_error() { echo -e "${RED}[ERROR]${NC} $1"; }

INSTALL_PREFIX="/usr/local"
AUTO_YES=false

# Parse arguments
for arg in "$@"; do
    case $arg in
        -y|--yes)
            AUTO_YES=true
            ;;
        -h|--help)
            echo "Usage: $0 [-y|--yes]"
            echo "  -y, --yes    Non-interactive mode (auto-confirm all prompts)"
            exit 0
            ;;
    esac
done

# Check if running in non-interactive mode (piped from curl)
if [[ ! -t 0 ]]; then
    AUTO_YES=true
fi

confirm() {
    local prompt="$1"
    if [[ "$AUTO_YES" == true ]]; then
        echo "$prompt [y/N] y (auto)"
        return 0
    fi
    read -p "$prompt (y/N) " -n 1 -r
    echo
    [[ $REPLY =~ ^[Yy]$ ]]
}

main() {
    echo "=========================================="
    echo "  TuxNite Uninstallation"
    echo "=========================================="
    echo
    
    if ! confirm "This will remove TuxNite but keep Waydroid and your Android data. Continue?"; then
        exit 0
    fi
    
    # Stop and disable daemon
    log_info "Stopping TuxNite daemon..."
    systemctl --user stop tuxnited.service 2>/dev/null || true
    systemctl --user disable tuxnited.service 2>/dev/null || true
    
    # Remove installed files
    log_info "Removing installed files..."
    
    # Binaries
    sudo rm -f "$INSTALL_PREFIX/bin/tuxnite"
    sudo rm -f "$INSTALL_PREFIX/bin/tuxnited"
    sudo rm -f "$INSTALL_PREFIX/bin/tuxnite-cli"
    sudo rm -f "$INSTALL_PREFIX/bin/tuxnite-bench"
    sudo rm -f "$INSTALL_PREFIX/bin/install-tuxnite.sh"
    sudo rm -f "$INSTALL_PREFIX/bin/uninstall-tuxnite.sh"
    
    # Systemd service
    sudo rm -f /etc/systemd/user/tuxnited.service
    sudo rm -f "$HOME/.config/systemd/user/tuxnited.service"
    
    # D-Bus policy
    sudo rm -f /usr/share/dbus-1/system.d/id.tuxnite.Manager1.conf
    
    # Polkit policy
    sudo rm -f /usr/share/polkit-1/actions/org.tuxnite.helper.policy
    
    # Desktop entry
    sudo rm -f /usr/share/applications/tuxnite.desktop
    sudo rm -f "$HOME/.local/share/applications/tuxnite.desktop"
    
    # Icons
    sudo rm -rf /usr/share/icons/hicolor/*/apps/tuxnite.*
    sudo rm -rf /usr/share/icons/hicolor/scalable/apps/tuxnite.svg
    
    # Metainfo
    sudo rm -f /usr/share/metainfo/io.github.tuxnite.metainfo.xml
    
    # Update desktop database
    sudo update-desktop-database /usr/share/applications 2>/dev/null || true
    sudo gtk-update-icon-cache /usr/share/icons/hicolor 2>/dev/null || true
    
    # Ask about user data
    echo
    if confirm "Remove user configuration and data? (~/.config/tuxnite, ~/.local/share/tuxnite, ~/.cache/tuxnite)"; then
        log_info "Removing user data..."
        rm -rf "$HOME/.config/tuxnite"
        rm -rf "$HOME/.local/share/tuxnite"
        rm -rf "$HOME/.cache/tuxnite"
        log_success "User data removed."
    else
        log_info "User data preserved."
    fi
    
    # Ask about Waydroid
    echo
    if confirm "Also remove Waydroid and all Android data?"; then
        log_warning "Removing Waydroid..."
        systemctl --user stop waydroid-container.service 2>/dev/null || true
        systemctl --user disable waydroid-container.service 2>/dev/null || true
        waydroid session stop 2>/dev/null || true
        sudo waydroid container stop 2>/dev/null || true
        
        # Remove Waydroid package
        if command -v apt &> /dev/null; then
            sudo apt remove --purge -y waydroid
        elif command -v dnf &> /dev/null; then
            sudo dnf remove -y waydroid
        elif command -v pacman &> /dev/null; then
            sudo pacman -Rns --noconfirm waydroid
        fi
        
        sudo rm -rf /var/lib/waydroid
        sudo rm -rf /etc/waydroid
        log_success "Waydroid removed."
    else
        log_info "Waydroid preserved."
    fi
    
    # Remove kernel modules config
    sudo rm -f /etc/modules-load.d/tuxnite.conf
    
    log_success "TuxNite uninstalled successfully!"
    echo
    echo "Note: You may need to log out and back in for all changes to take effect."
}

main "$@"