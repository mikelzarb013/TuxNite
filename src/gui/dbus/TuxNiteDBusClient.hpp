// TuxNiteDBusClient.hpp
#ifndef TUXNITE_DBUS_CLIENT_HPP
#define TUXNITE_DBUS_CLIENT_HPP

#include <QObject>
#include <QDBusInterface>
#include <QDBusConnection>
#include <QDBusReply>
#include <QVariantMap>
#include <QTimer>

class TuxNiteDBusClient : public QObject {
    Q_OBJECT

public:
    explicit TuxNiteDBusClient(QObject *parent = nullptr);
    ~TuxNiteDBusClient() override;

    bool isConnected() const { return m_connected; }
    bool isSystemTrayAvailable() const { return true; }

    void requestInitialState();
    void showNotification(const QString &title, const QString &message, bool isError = false);

    // Async methods
    Q_INVOKABLE void startAndroid();
    Q_INVOKABLE void stopAndroid();
    Q_INVOKABLE void restartAndroid();
    Q_INVOKABLE void launchFortnite();
    Q_INVOKABLE void launchChrome();
    Q_INVOKABLE void openPlayStore();
    Q_INVOKABLE void runFirstTimeSetup();
    Q_INVOKABLE void setResolution(int width, int height);
    Q_INVOKABLE void setFpsLimit(int limit);
    Q_INVOKABLE void setVsync(bool enabled);
    Q_INVOKABLE void setDisplayMode(const QString &mode);
    Q_INVOKABLE void setPerformanceProfile(const QString &profile);
    Q_INVOKABLE void setGraphicsBackend(const QString &backend);

signals:
    void stateChanged(const QString &state);
    void healthChanged(const QString &healthJson);
    void error(const QString &errorName, const QString &message);
    void fortniteUpdateAvailable(const QString &version);
    void setupProgress(const QString &step, int progress);
    void setupComplete(const QVariantMap &report);
    void profileChanged(const QString &profile);
    void gpuBackendChanged(const QString &backend);

private:
    void setupConnections();
    void onStateChanged(const QDBusMessage &msg);
    void onHealthChanged(const QDBusMessage &msg);
    void onError(const QDBusMessage &msg);
    void onFortniteUpdateAvailable(const QDBusMessage &msg);
    void onSetupProgress(const QDBusMessage &msg);
    void onSetupComplete(const QDBusMessage &msg);

    QDBusInterface *m_interface = nullptr;
    bool m_connected = false;
    QTimer *m_reconnectTimer = nullptr;
};

#endif // TUXNITE_DBUS_CLIENT_HPP
