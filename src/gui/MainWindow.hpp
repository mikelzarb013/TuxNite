// MainWindow.hpp
#ifndef MAIN_WINDOW_HPP
#define MAIN_WINDOW_HPP

#include <QMainWindow>
#include <QStackedWidget>
#include <QListWidget>
#include <QDBusInterface>
#include <QDBusConnection>
#include <QTimer>
#include <QCloseEvent>
#include <memory>

class DashboardPage;
class DisplaySettingsPage;
class PerformanceSettingsPage;
class AndroidSettingsPage;
class MonitoringPage;
class TuxNiteDBusClient;
class ConfigManager;

class MainWindow : public QMainWindow {
    Q_OBJECT

public:
    explicit MainWindow(QWidget *parent = nullptr);
    ~MainWindow() override;

protected:
    void closeEvent(QCloseEvent *event) override;

public slots:
    void startAndroid();
    void stopAndroid();
    void restartAndroid();
    void launchFortnite();
    void launchChrome();
    void openPlayStore();
    void runFirstTimeSetup();
    void onStateChanged(const QString &state);
    void onHealthChanged(const QString &healthJson);
    void onError(const QString &errorName, const QString &message);
    void onFortniteUpdateAvailable(const QString &version);
    void onSetupProgress(const QString &step, int progress);
    void onSetupComplete(const QVariantMap &report);

private:
    void setupUI();
    void setupNavigation();
    void setupDBus();
    void setupConnections();
    void applyTheme();
    void updateStatusDisplay(const QString &state);
    void updateHealthDisplay(const QString &healthJson);
    void showNotification(const QString &title, const QString &message, bool isError = false);

    QStackedWidget *m_stackedWidget = nullptr;
    QListWidget *m_navigationList = nullptr;
    
    DashboardPage *m_dashboardPage = nullptr;
    DisplaySettingsPage *m_displaySettingsPage = nullptr;
    PerformanceSettingsPage *m_performanceSettingsPage = nullptr;
    AndroidSettingsPage *m_androidSettingsPage = nullptr;
    MonitoringPage *m_monitoringPage = nullptr;

    TuxNiteDBusClient *m_dbusClient = nullptr;
    ConfigManager *m_configManager = nullptr;
    
    QTimer *m_statusTimer = nullptr;
};

#endif // MAIN_WINDOW_HPP