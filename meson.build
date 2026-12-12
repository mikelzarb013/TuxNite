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
systemd_user_unitdir = join_paths(prefix, 'lib/systemd/user')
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

# Qt 6 - use pkg-config dependencies
qt6_deps = [
  dependency('Qt6Core', required: true),
  dependency('Qt6Widgets', required: true),
  dependency('Qt6Gui', required: true),
  dependency('Qt6DBus', required: true),
  dependency('Qt6Charts', required: true),
  dependency('Qt6Svg', required: true),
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

# Check for required Rust version
rust_version = run_command('rustc', '--version', check: true).stdout().strip()
message('Rust version: ' + rust_version)

# =============================================================================
# Build Rust crates with cargo via custom_target
# =============================================================================

# Custom target to build Rust crates with cargo
# We use a stamp file to track completion since cargo outputs to a different directory
rust_build_stamp = custom_target('rust-crates-stamp',
  output: 'rust-crates-stamp',
  command: [
    find_program('cargo', required: true),
    'build', '--release', '--workspace',
    '--manifest-path', join_paths(meson.current_source_dir(), 'Cargo.toml'),
    '--target-dir', join_paths(meson.current_build_dir(), 'target'),
    '&&', 'touch', '@OUTPUT@',
  ],
  build_by_default: true,
  build_always_stale: false,
  env: {
    'CARGO_HOME': join_paths(meson.current_build_dir(), 'cargo-home'),
  },
  console: true,
)

# Create dependency objects for the built binaries
# The actual binaries will be in the target/release directory
tuxnited_path = join_paths(meson.current_build_dir(), 'target', 'release', 'tuxnited')
tuxnite_cli_path = join_paths(meson.current_build_dir(), 'target', 'release', 'tuxnite-cli')
tuxnite_shared_path = join_paths(meson.current_build_dir(), 'target', 'release', 'libtuxnite_shared.a')

# Custom targets to copy the pre-built binaries for installation
# Use custom_target with generated files that depend on the rust build
install_tuxnited = custom_target('install-tuxnited',
  output: 'tuxnited',
  command: [
    find_program('cp', required: true),
    join_paths(meson.current_build_dir(), 'target', 'release', 'tuxnited'),
    '@OUTPUT@',
  ],
  install: true,
  install_dir: bindir,
  build_by_default: true,
  depends: [rust_build_stamp],
)

install_tuxnite_cli = custom_target('install-tuxnite-cli',
  output: 'tuxnite-cli',
  command: [
    find_program('cp', required: true),
    join_paths(meson.current_build_dir(), 'target', 'release', 'tuxnite-cli'),
    '@OUTPUT@',
  ],
  install: true,
  install_dir: bindir,
  build_by_default: true,
  depends: [rust_build_stamp],
)

# Dummy targets for build dependency ordering
tuxnited = custom_target('tuxnited',
  output: 'tuxnited-stamp',
  command: [find_program('touch', required: true), '@OUTPUT@'],
  depends: [install_tuxnited],
  build_by_default: true,
)

tuxnite_cli = custom_target('tuxnite-cli',
  output: 'tuxnite-cli-stamp',
  command: [find_program('touch', required: true), '@OUTPUT@'],
  depends: [install_tuxnite_cli],
  build_by_default: true,
)

# =============================================================================
# GUI Application (tuxnite) - Qt 6 C++
# =============================================================================

# Qt 6 preprocessing - moc and qrc generation
qt6 = import('qt6')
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

gui_moc = qt6.compile_moc(headers: gui_moc_headers)

gui_qrc = qt6.compile_resources(sources: ['src/gui/resources.qrc'])

tuxnite_gui = executable('tuxnite',
  gui_sources,
  gui_moc,
  gui_qrc,
  dependencies: qt6_deps,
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

# Scalable SVG icon (primary icon)
svg_icon = configure_file(
  input: 'assets/icons/tuxnite.svg',
  output: 'tuxnite.svg',
  copy: true,
  install: true,
  install_dir: join_paths(icon_dir, 'scalable', 'apps'),
)

# Note: PNG icons would be generated from SVG using rsvg-convert during build
# For now, only the scalable SVG icon is installed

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

# Rust unit tests - using rust.test() method
# Note: rust.test() requires a target to test
# Skip tests for now as they require additional setup

# Integration tests (Python) - disabled for now
# integration_test_deps = [
#   dependency('python3', required: true),
# ]
#
# integration_test = run_command(
#   'python3', '-m', 'pytest', 'tests/integration/',
#   env: {
#     'TUXNITE_TEST_MODE': '1',
#     'PATH': join_paths(bindir, ':') + ':' + environment.get('PATH', ''),
#   },
#   check: false,
# )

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
  'Qt 6 Version': '6.8.2',
  'Daemon': 'tuxnited (Rust)',
  'CLI': 'tuxnite-cli (Rust)',
  'GUI': 'tuxnite (Qt 6 C++)',
  'Systemd Service': 'tuxnited.service',
  'D-Bus Policy': 'id.tuxnite.Manager1.conf',
  'Polkit Policy': 'org.tuxnite.helper.policy',
  'Desktop Entry': 'tuxnite.desktop',
}

# Print summary
foreach key, value : summary
  message(key + ': ' + value)
endforeach