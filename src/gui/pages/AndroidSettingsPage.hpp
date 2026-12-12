// AndroidSettingsPage.hpp
#ifndef ANDROID_SETTINGS_PAGE_HPP
#define ANDROID_SETTINGS_PAGE_HPP

#include <QWidget>
#include <QVBoxLayout>
#include <QLabel>
#include <QPushButton>
#include <QGroupBox>
#include <QGridLayout>
#include <QProgressBar>
#include <QListWidget>

class AndroidSettingsPage : public QWidget {
    Q_OBJECT

public:
    explicit AndroidSettingsPage(QWidget *parent = nullptr);

signals:
    void refreshAppsRequested();
    void uninstallAppRequested(const QString &packageName);
    void openPlayStoreRequested();

private:
    void setupUI();
    void populateInstalledApps();
    
    // Android version
    QLabel *m_androidVersionLabel = nullptr;
    
    // Installed apps
    QListWidget *m_appsList = nullptr;
    QPushButton *m_refreshAppsBtn = nullptr;
    
    // Storage
    QProgressBar *m_storageBar = nullptr;
    QLabel *m_storageLabel = nullptr;
    
    // Network
    QLineEdit *m_dnsEdit = nullptr;
    QPushButton *m_applyNetworkBtn = nullptr;
    
    // Google Services
    QLabel *m_googleServicesStatus = nullptr;
    QPushButton *m_certifyDeviceBtn = nullptr;
    QPushButton *m_openPlayStoreBtn = nullptr;
};

#endif // ANDROID_SETTINGS_PAGE_HPP