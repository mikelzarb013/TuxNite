// ConfigManager.cpp
#include "ConfigManager.hpp"
#include <QSettings>
#include <QStandardPaths>
#include <QDir>

ConfigManager::ConfigManager(QObject *parent)
    : QObject(parent) {
    // Use user config directory
    QString configDir = QStandardPaths::writableLocation(QStandardPaths::AppConfigLocation);
    QDir().mkpath(configDir);
    
    QString configFile = QDir(configDir).filePath("tuxnite.conf");
    m_settings = new QSettings(configFile, QSettings::IniFormat, this);
    
    loadDefaults();
}

ConfigManager::~ConfigManager() = default;

QVariant ConfigManager::get(const QString &key, const QVariant &defaultValue) const {
    return m_settings->value(key, defaultValue);
}

void ConfigManager::set(const QString &key, const QVariant &value) {
    m_settings->setValue(key, value);
    emit configChanged(key, value);
}

QString ConfigManager::getString(const QString &key, const QString &defaultValue) const {
    return m_settings->value(key, defaultValue).toString();
}

int ConfigManager::getInt(const QString &key, int defaultValue) const {
    return m_settings->value(key, defaultValue).toInt();
}

bool ConfigManager::getBool(const QString &key, bool defaultValue) const {
    return m_settings->value(key, defaultValue).toBool();
}

double ConfigManager::getDouble(const QString &key, double defaultValue) const {
    return m_settings->value(key, defaultValue).toDouble();
}

void ConfigManager::setString(const QString &key, const QString &value) {
    set(key, value);
}

void ConfigManager::setInt(const QString &key, int value) {
    set(key, value);
}

void ConfigManager::setBool(const QString &key, bool value) {
    set(key, value);
}

void ConfigManager::setDouble(const QString &key, double value) {
    set(key, value);
}

QVariantMap ConfigManager::getDisplayConfig() const {
    QVariantMap config;
    config["width"] = getInt("display/width", 1920);
    config["height"] = getInt("display/height", 1080);
    config["refresh_rate"] = getInt("display/refresh_rate", 144);
    config["fps_limit"] = getInt("display/fps_limit", 0);
    config["vsync"] = getBool("display/vsync", false);
    config["frame_pacing"] = getBool("display/frame_pacing", true);
    config["mode"] = getString("display/mode", "Fullscreen");
    config["scaling"] = getDouble("display/scaling", 1.0);
    return config;
}

void ConfigManager::setDisplayConfig(const QVariantMap &config) {
    for (auto it = config.constBegin(); it != config.constEnd(); ++it) {
        set(QString("display/%1").arg(it.key()), it.value());
    }
}

QVariantMap ConfigManager::getPerformanceConfig() const {
    QVariantMap config;
    config["profile"] = getString("performance/profile", "Balanced");
    config["cpu_cores"] = getInt("performance/cpu_cores", 0);
    config["ram_mb"] = getInt("performance/ram_mb", 0);
    config["cpu_governor"] = getString("performance/cpu_governor", "auto");
    config["cpu_epp"] = getString("performance/cpu_epp", "auto");
    config["gpu_backend"] = getString("performance/gpu_backend", "Auto");
    config["translation_backend"] = getString("performance/translation_backend", "Auto");
    config["background_apps_limit"] = getString("performance/background_apps_limit", "balanced");
    return config;
}

void ConfigManager::setPerformanceConfig(const QVariantMap &config) {
    for (auto it = config.constBegin(); it != config.constEnd(); ++it) {
        set(QString("performance/%1").arg(it.key()), it.value());
    }
}

QVariantMap ConfigManager::getInputConfig() const {
    QVariantMap config;
    config["key_mapping_profile"] = getString("input/key_mapping_profile", "default");
    config["mouse_sensitivity"] = getDouble("input/mouse_sensitivity", 1.0);
    config["mouse_acceleration"] = getBool("input/mouse_acceleration", false);
    config["controller_passthrough"] = getBool("input/controller_passthrough", true);
    return config;
}

void ConfigManager::setInputConfig(const QVariantMap &config) {
    for (auto it = config.constBegin(); it != config.constEnd(); ++it) {
        set(QString("input/%1").arg(it.key()), it.value());
    }
}

void ConfigManager::loadDefaults() {
    // Only set defaults if not already set
    if (!m_settings->contains("display/width")) {
        setInt("display/width", 1920);
        setInt("display/height", 1080);
        setInt("display/refresh_rate", 144);
        setInt("display/fps_limit", 0);
        setBool("display/vsync", false);
        setBool("display/frame_pacing", true);
        setString("display/mode", "Fullscreen");
        setDouble("display/scaling", 1.0);
        
        setString("performance/profile", "Balanced");
        setInt("performance/cpu_cores", 0);
        setInt("performance/ram_mb", 0);
        setString("performance/cpu_governor", "auto");
        setString("performance/cpu_epp", "auto");
        setString("performance/gpu_backend", "Auto");
        setString("performance/translation_backend", "Auto");
        setString("performance/background_apps_limit", "balanced");
        
        setString("input/key_mapping_profile", "default");
        setDouble("input/mouse_sensitivity", 1.0);
        setBool("input/mouse_acceleration", false);
        setBool("input/controller_passthrough", true);
    }
}

void ConfigManager::resetToDefaults() {
    m_settings->clear();
    loadDefaults();
}