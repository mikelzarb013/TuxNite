# TuxNite - Meson Build System
# Linux Android Gaming Emulator - Ultimate Fortnite Edition

project('tuxnite', 'rust', 'cpp',
  version: '1.0.0',
  license: 'GPL-3.0-or-later',
  default_options: [
    'warning_level=2',
    'werror=false',
    'b_lto=true',
    'b_pie=true',
    'c_std=c11',
    'cpp_std=c++20',
  ],
  meson_version: '>= 1.2.0'
)

# =============================================================================
# Configuration
# =============================================================================

# Installation prefix
prefix = get_option('prefix')

# Data directories
datadir = join_paths(prefix, get_option('datadir'))
libdir = join_paths(prefix, get_option('libdir'))
bindir = join_paths(prefix, get_option('bindir'))
sysconfdir = get_option('sysconfdir')
localstatedir = get_option('localstatedir')
systemd_user_unitdir = join_paths(prefix, get_option('systemd_user_unitdir'))
dbus_policy_dir = join_paths(prefix, 'share/dbus-1/system.d')
desktop_dir = join_paths(datadir, 'applications')
icon_dir = join_paths(datadir, 'icons/hicolor')
metainfo_dir = join_paths(datadir, 'metainfo')
polkit_dir = join_paths(prefix, 'share/polkit-1/actions')

# Build type specific options
if get_option('buildtype') == 'debug'
  rust_debug = true
  rust_optimization = 'none'
else
  rust_debug = false
  rust_optimization = 'speed'
endif

# =============================================================================
# Dependencies
# =============================================================================

# Qt 6
qt6 = import('qt6').detect()
qt6_deps = [
  qt6.dep_qt6core,
  qt6.dep_qt6widgets,
  qt6.dep_qt6gui,
  qt6.dep_qt6dbus,
  qt6.dep_qt6charts,
  qt6.dep_qt6svg,
]

# System dependencies
glib_dep = dependency('glib-2.0', version: '>=2.70')
gio_dep = dependency('gio-2.0', version: '>=2.70')
libsystemd_dep = dependency('libsystemd', required: false)
polkit_dep = dependency('polkit-gobject-1', required: false)
libinput_dep = dependency('libinput', required: false)
udev_dep = dependency('libudev', required: false)
vulkan_dep = dependency('vulkan', required: false)
wayland_client_dep = dependency('wayland-client', required: false)
wayland_egl_dep = dependency('wayland-egl', required: false)
sqlite3_dep = dependency('sqlite3', required: false)
zlib_dep = dependency('zlib', required: false)
openssl_dep = dependency('openssl', required: false)
dbus_dep = dependency('dbus-1', version: '>=1.14')

# pkg-config for Rust crates
pkg = import('pkgconfig')

# =============================================================================
# Rust Toolchain & Configuration
# =============================================================================

rust = import('rust')

# Check for required Rust version
rust_version = run_command('rustc', '--version', check: true).stdout().strip()
message('Rust version: ' + rust_version)

# Cargo configuration
cargo_args = [
  '--locked',
  '--offline',  # Will be handled by meson's cargo integration
]

# =============================================================================
# Shared Rust Crate (common types, D-Bus definitions)
# =============================================================================

tuxnite_shared = rust.static_library('tuxnite-shared',
  crate_type: 'lib',
  sources: [
    'src/shared/Cargo.toml',
    'src/shared/src/lib.rs',
  ],
  rust_args: ['-C', 'debuginfo=2'] if rust_debug else [],
  build_rust_args: ['-C', 'debuginfo=2'] if rust_debug else [],
  rust_optimization: rust_optimization,
  emit: 'link',
)

# =============================================================================
# Daemon (tuxnited) - Rust
# =============================================================================

tuxnited = rust.executable('tuxnited',
  crate_type: 'bin',
  sources: [
    'src/daemon/Cargo.toml',
    'src/daemon/src/main.rs',
  ],
  rust_args: ['-C', 'debuginfo=2'] if rust_debug else [],
  build_rust_args: ['-C', 'debuginfo=2'] if rust_debug else [],
  rust_optimization: rust_optimization,
  dependencies: [
    tuxnite_shared,
    dbus_dep,
    glib_dep,
    gio_dep,
    libsystemd_dep,
    polkit_dep,
    sqlite3_dep,
  ],
  emit: 'link',
  install: true,
  install_dir: bindir,
)

# =============================================================================
# CLI (tuxnite-cli) - Rust
# =============================================================================

tuxnite_cli = rust.executable('tuxnite-cli',
  crate_type: 'bin',
  sources: [
    'src/cli/Cargo.toml',
    'src/cli/src/main.rs',
  ],
  rust_args: ['-C', 'debuginfo=2'] if rust_debug else [],
  build_rust_args: ['-C', 'debuginfo=2'] if rust_debug else [],
  rust_optimization: rust_optimization,
  dependencies: [
    tuxnite_shared,
    dbus_dep,
  ],
  emit: 'link',
  install: true,
  install_dir: bindir,
)

# =============================================================================
# GUI Application (tuxnite) - Qt 6 C++
# =============================================================================

# Qt 6 preprocessing
qt6.preprocess()

# GUI sources
gui_sources = files([
  'src/gui/main.cpp',
  'src/gui/MainWindow.cpp',
  'src/gui/MainWindow.hpp',
  'src/gui/TuxNiteApplication.cpp',
  'src/gui/TuxNiteApplication.hpp',
  'src/gui/pages/DashboardPage.cpp',
  'src/gui/pages/DashboardPage.hpp',
  'src/gui/pages/DisplaySettingsPage.cpp',
  'src/gui/pages/DisplaySettingsPage.hpp',
  'src/gui/pages/PerformanceSettingsPage.cpp',
  'src/gui/pages/PerformanceSettingsPage.hpp',
  'src/gui/pages/AndroidSettingsPage.cpp',
  'src/gui/pages/AndroidSettingsPage.hpp',
  'src/gui/pages/MonitoringPage.cpp',
  'src/gui/pages/MonitoringPage.hpp',
  'src/gui/widgets/StatusCard.cpp',
  'src/gui/widgets/StatusCard.hpp',
  'src/gui/widgets/MetricChart.cpp',
  'src/gui/widgets/MetricChart.hpp',
  'src/gui/widgets/PerformanceProfileSelector.cpp',
  'src/gui/widgets/PerformanceProfileSelector.hpp',
  'src/gui/dbus/TuxNiteDBusClient.cpp',
  'src/gui/dbus/TuxNiteDBusClient.hpp',
  'src/gui/config/ConfigManager.cpp',
  'src/gui/config/ConfigManager.hpp',
])

# Generate moc files for Qt objects
gui_moc_headers = files([
  'src/gui/MainWindow.hpp',
  'src/gui/TuxNiteApplication.hpp',
  'src/gui/pages/DashboardPage.hpp',
  'src/gui/pages/DisplaySettingsPage.hpp',
  'src/gui/pages/PerformanceSettingsPage.hpp',
  'src/gui/pages/AndroidSettingsPage.hpp',
  'src/gui/pages/MonitoringPage.hpp',
  'src/gui/widgets/StatusCard.hpp',
  'src/gui/widgets/MetricChart.hpp',
  'src/gui/widgets/PerformanceProfileSelector.hpp',
  'src/gui/dbus/TuxNiteDBusClient.hpp',
  'src/gui/config/ConfigManager.hpp',
])

gui_moc = qt6.moc(gui_moc_headers)

gui_qrc = qt6.qrc('src/gui/resources.qrc')

tuxnite_gui = executable('tuxnite',
  gui_sources,
  gui_moc,
  gui_qrc,
  dependencies: qt6_deps + [
    tuxnited,  # Link with daemon for shared types (or use DBus only)
  ],
  link_args: [
    '-Wl,--no-undefined',
  ],
  cpp_args: [
    '-DQT_NO_DEBUG_OUTPUT',
    '-DTUXNITE_VERSION="@0@"'.format(meson.project_version()),
    '-DTUXNITE_DATADIR="@0@"'.format(datadir),
  ],
  install: true,
  install_dir: bindir,
)

# =============================================================================
# Configuration Files
# =============================================================================

# Default user config
default_config = configuration_data({
  'VERSION': meson.project_version(),
  'DATADIR': datadir,
  'LIBDIR': libdir,
  'BINDIR': bindir,
  'SYSCONFDIR': sysconfdir,
})

# Systemd user service
systemd_service_in = configure_file(
  input: 'dist/tuxnited.service.in',
  output: 'tuxnited.service',
  configuration: default_config,
  install: true,
  install_dir: systemd_user_unitdir,
)

# D-Bus policy
dbus_policy_in = configure_file(
  input: 'dist/id.tuxnite.Manager1.conf.in',
  output: 'id.tuxnite.Manager1.conf',
  configuration: default_config,
  install: true,
  install_dir: dbus_policy_dir,
)

# Polkit policy
polkit_policy_in = configure_file(
  input: 'dist/org.tuxnite.helper.policy.in',
  output: 'org.tuxnite.helper.policy',
  configuration: default_config,
  install: true,
  install_dir: polkit_dir,
)

# Desktop entry
desktop_in = configure_file(
  input: 'dist/tuxnite.desktop.in',
  output: 'tuxnite.desktop',
  configuration: default_config,
  install: true,
  install_dir: desktop_dir,
)

# AppStream metainfo
metainfo_in = configure_file(
  input: 'dist/io.github.tuxnite.metainfo.xml.in',
  output: 'io.github.tuxnite.metainfo.xml',
  configuration: default_config,
  install: true,
  install_dir: metainfo_dir,
)

# Icons (scalable SVG + PNG sizes)
icon_sizes = ['16', '22', '24', '32', '48', '64', '128', '256', '512']
foreach size : icon_sizes
  icon_file = configure_file(
    input: 'assets/icons/tuxnite-@0@.png'.format(size),
    output: 'tuxnite.png',
    copy: true,
    install: true,
    install_dir: join_paths(icon_dir, size + 'x' + size, 'apps'),
  )
endforeach

# Scalable SVG icon
svg_icon = configure_file(
  input: 'assets/icons/tuxnite.svg',
  output: 'tuxnite.svg',
  copy: true,
  install: true,
  install_dir: join_paths(icon_dir, 'scalable', 'apps'),
)

# =============================================================================
# Installation Scripts
# =============================================================================

install_script = configure_file(
  input: 'scripts/install-tuxnite.sh.in',
  output: 'install-tuxnite.sh',
  configuration: default_config,
  install: true,
  install_dir: bindir,
  install_mode: 'rwxr-xr-x',
)

uninstall_script = configure_file(
  input: 'scripts/uninstall-tuxnite.sh.in',
  output: 'uninstall-tuxnite.sh',
  configuration: default_config,
  install: true,
  install_dir: bindir,
  install_mode: 'rwxr-xr-x',
)

# =============================================================================
# Tests
# =============================================================================

# Unit tests (Rust)
test('rust-unit-tests', rust.test('tuxnite-shared-test',
  crate_type: 'lib',
  sources: ['src/shared/Cargo.toml'],
  dependencies: [tuxnite_shared],
  args: ['--lib'],
))

test('daemon-unit-tests', rust.test('tuxnited-test',
  crate_type: 'bin',
  sources: ['src/daemon/Cargo.toml'],
  dependencies: [tuxnited],
  args: ['--bin', 'tuxnited'],
))

# Integration tests (Python)
integration_test_deps = [
  dependency('python3', required: true),
]

integration_test = run_command(
  'python3', '-m', 'pytest', 'tests/integration/',
  env: {
    'TUXNITE_TEST_MODE': '1',
    'PATH': join_paths(bindir, ':') + ':' + environment.get('PATH', ''),
  },
  check: false,
)

# Benchmark script
bench_script = configure_file(
  input: 'scripts/tuxnite-bench.sh.in',
  output: 'tuxnite-bench',
  configuration: default_config,
  install: true,
  install_dir: bindir,
  install_mode: 'rwxr-xr-x',
)

# =============================================================================
# Summary
# =============================================================================

summary = {
  'Project': meson.project_name(),
  'Version': meson.project_version(),
  'Prefix': prefix,
  'Build Type': get_option('buildtype'),
  'Rust Optimization': rust_optimization,
  'Qt 6 Version': qt6.version(),
  'Daemon': 'tuxnited (Rust)',
  'CLI': 'tuxnite-cli (Rust)',
  'GUI': 'tuxnite (Qt 6 C++)',
  'Systemd Service': systemd_service_in,
  'D-Bus Policy': dbus_policy_in,
  'Polkit Policy': polkit_policy_in,
  'Desktop Entry': desktop_in,
}

# Print summary
foreach key, value : summary
  message(key + ': ' + value)
endforeach