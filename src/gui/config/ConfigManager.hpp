// ConfigManager.hpp
#ifndef CONFIG_MANAGER_HPP
#define CONFIG_MANAGER_HPP

#include <QObject>
#include <QSettings>
#include <QVariantMap>

class ConfigManager : public QObject {
    Q_OBJECT

public:
    explicit ConfigManager(QObject *parent = nullptr);
    ~ConfigManager() override;

    QVariant get(const QString &key, const QVariant &defaultValue = QVariant()) const;
    void set(const QString &key, const QVariant &value);
    
    // Convenience methods
    QString getString(const QString &key, const QString &defaultValue = "") const;
    int getInt(const QString &key, int defaultValue = 0) const;
    bool getBool(const QString &key, bool defaultValue = false) const;
    double getDouble(const QString &key, double defaultValue = 0.0) const;
    
    void setString(const QString &key, const QString &value);
    void setInt(const QString &key, int value);
    void setBool(const QString &key, bool value);
    void setDouble(const QString &key, double value);
    
    // Config groups
    QVariantMap getDisplayConfig() const;
    void setDisplayConfig(const QVariantMap &config);
    
    QVariantMap getPerformanceConfig() const;
    void setPerformanceConfig(const QVariantMap &config);
    
    QVariantMap getInputConfig() const;
    void setInputConfig(const QVariantMap &config);
    
    void resetToDefaults();

signals:
    void configChanged(const QString &key, const QVariant &value);

private:
    QSettings *m_settings = nullptr;
    void loadDefaults();
};

#endif // CONFIG_MANAGER_HPP