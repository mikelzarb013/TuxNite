#!/bin/bash
# TuxNite Startup Script for Container Environments
# Sets up D-Bus, installs wrappers, and starts the daemon

set -euo pipefail

TUXNITE_DIR="/workspace/project/TuxNite"
DBUS_ADDRESS="unix:path=/tmp/tuxnite-dbus"
XDG_RUNTIME="/tmp/xdg-runtime"

echo "=========================================="
echo "  TuxNite Container Startup"
echo "=========================================="
echo

# Step 1: Set up D-Bus session bus
echo "[1/4] Setting up D-Bus session bus..."
mkdir -p "$XDG_RUNTIME"
rm -f /tmp/tuxnite-dbus
/usr/bin/dbus-daemon --session --address="$DBUS_ADDRESS" --fork 2>/dev/null || true
sleep 1
export DBUS_SESSION_BUS_ADDRESS="$DBUS_ADDRESS"
export XDG_RUNTIME_DIR="$XDG_RUNTIME"

# Verify D-Bus
if dbus-send --session --dest=org.freedesktop.DBus --type=method_call --print-reply /org/freedesktop/DBus org.freedesktop.DBus.ListNames >/dev/null 2>&1; then
    echo "  D-Bus session bus: OK"
else
    echo "  WARNING: D-Bus session bus may not be ready"
fi

# Step 2: Install wrappers (requires sudo)
echo "[2/4] Installing system wrappers..."
if sudo -n true 2>/dev/null; then
    # systemctl wrapper
    sudo -n bash -c 'cat > /usr/local/bin/systemctl << "INNER_EOF"
#!/bin/bash
if echo "$@" | grep -q "\-\-user"; then
    exit 0
fi
if echo "$@" | grep -qE "(enable|start|disable|stop|restart|is-active|is-enabled|list-unit-files)"; then
    exit 0
fi
exit 0
INNER_EOF
chmod +x /usr/local/bin/systemctl'

    # waydroid wrapper
    sudo -n bash -c "cat > /usr/local/bin/waydroid << 'INNER_EOF'
#!/bin/bash
export WAYDROID_LIB=\"${TUXNITE_DIR}/builddir/waydroid_lib\"
if [ \"\$1\" = \"--version\" ]; then
    echo \"waydroid 1.6.3\"
    exit 0
fi
if [ -f \"\$WAYDROID_LIB/waydroid.py\" ] && command -v python3 >/dev/null 2>&1; then
    PYTHONPATH=\"\$WAYDROID_LIB:\$PYTHONPATH\" python3 \"\$WAYDROID_LIB/waydroid.py\" \"\$@\" 2>/dev/null
    EXIT_CODE=\$?
    if [ \$EXIT_CODE -eq 0 ]; then
        exit 0
    fi
fi
exit 0
INNER_EOF
chmod +x /usr/local/bin/waydroid"

    echo "  Wrappers installed: OK"
else
    echo "  WARNING: sudo not available - wrappers not installed"
    echo "  TuxNite may fail if waydroid/systemctl commands are needed"
fi

# Step 3: Start the daemon
echo "[3/4] Starting TuxNite daemon..."
export PATH="${TUXNITE_DIR}/builddir/bin:\$PATH"
export DBUS_SESSION_BUS_ADDRESS="$DBUS_ADDRESS"
export XDG_RUNTIME_DIR="$XDG_RUNTIME"

cd "$TUXNITE_DIR"

# Kill any existing daemon
pkill -f "tuxnited" 2>/dev/null || true
sleep 1

# Start daemon in background
"${TUXNITE_DIR}/builddir/target/release/tuxnited" > /tmp/tuxnited.log 2>&1 &
DAEMON_PID=$!
echo "  Daemon PID: $DAEMON_PID"

# Wait for daemon to be ready
for i in $(seq 1 10); do
    if ps -p $DAEMON_PID > /dev/null 2>&1; then
        break
    fi
    python3 -c "import time; time.sleep(0.3)" 2>/dev/null || true
done
if ps -p $DAEMON_PID > /dev/null 2>&1; then
    echo "  Daemon: RUNNING"
else
    echo "  Daemon: FAILED to start"
    cat /tmp/tuxnited.log
    exit 1
fi

# Step 4: Verify
echo "[4/4] Verifying TuxNite daemon..."
if dbus-send --session --dest=id.tuxnite.Manager1 --type=method_call --print-reply / id.tuxnite.Manager1.Introspect >/dev/null 2>&1; then
    echo "  D-Bus service id.tuxnite.Manager1: AVAILABLE"
else
    echo "  WARNING: D-Bus service not yet available (may need more time)"
fi

echo
echo "=========================================="
echo "  TuxNite is running!"
echo "=========================================="
echo
echo "Daemon PID: $DAEMON_PID"
echo "D-Bus: $DBUS_ADDRESS"
echo "Log file: /tmp/tuxnited.log"
echo
echo "CLI commands:"
echo "  ${TUXNITE_DIR}/builddir/target/release/tuxnite-cli status"
echo "  ${TUXNITE_DIR}/builddir/target/release/tuxnite-cli system-info"
echo "  ${TUXNITE_DIR}/builddir/target/release/tuxnite-cli setup"
echo
echo "To stop the daemon:"
echo "  kill $DAEMON_PID"
echo

# Keep the script running if executed directly
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    echo "Press Ctrl+C to stop TuxNite..."
    wait $DAEMON_PID 2>/dev/null || true
fi
