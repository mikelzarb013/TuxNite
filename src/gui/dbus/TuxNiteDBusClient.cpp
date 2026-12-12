// TuxNiteDBusClient.cpp
#include "TuxNiteDBusClient.hpp"
#include <QDBusInterface>
#include <QDBusConnection>
#include <QDBusReply>
#include <QDBusMessage>
#include <QDebug>
#include <QTimer>

TuxNiteDBusClient::TuxNiteDBusClient(QObject *parent)
    : QObject(parent) {
    setupConnections();
    
    // Retry connection
    m_reconnectTimer = new QTimer(this);
    m_reconnectTimer->setInterval(2000);
    m_reconnectTimer->setSingleShot(true);
    connect(m_reconnectTimer, &QTimer::timeout, this, &TuxNiteDBusClient::setupConnections);
    m_reconnectTimer->start();
}

TuxNiteDBusClient::~TuxNiteDBusClient() {
    delete m_interface;
}

void TuxNiteDBusClient::setupConnections() {
    m_interface = new QDBusInterface(
        "id.tuxnite.Manager1",
        "/id/tuxnite/Manager1",
        "id.tuxnite.Manager1",
        QDBusConnection::sessionBus(),
        this
    );

    if (!m_interface->isValid()) {
        m_connected = false;
        qWarning() << "D-Bus interface not valid, retrying...";
        m_reconnectTimer->start();
        return;
    }

    m_connected = true;
    qDebug() << "Connected to TuxNite D-Bus service";

    // Connect to signals
    QDBusConnection::sessionBus().connect(
        "id.tuxnite.Manager1",
        "/id/tuxnite/Manager1",
        "id.tuxnite.Manager1",
        "StateChanged",
        this,
        SLOT(onStateChanged(QDBusMessage))
    );

    QDBusConnection::sessionBus().connect(
        "id.tuxnite.Manager1",
        "/id/tuxnite/Manager1",
        "id.tuxnite.Manager1",
        "HealthChanged",
        this,
        SLOT(onHealthChanged(QDBusMessage))
    );

    QDBusConnection::sessionBus().connect(
        "id.tuxnite.Manager1",
        "/id/tuxnite/Manager1",
        "id.tuxnite.Manager1",
        "Error",
        this,
        SLOT(onError(QDBusMessage))
    );

    QDBusConnection::sessionBus().connect(
        "id.tuxnite.Manager1",
        "/id/tuxnite/Manager1",
        "id.tuxnite.Manager1",
        "FortniteUpdateAvailable",
        this,
        SLOT(onFortniteUpdateAvailable(QDBusMessage))
    );

    QDBusConnection::sessionBus().connect(
        "id.tuxnite.Manager1",
        "/id/tuxnite/Manager1",
        "id.tuxnite.Manager1",
        "SetupProgress",
        this,
        SLOT(onSetupProgress(QDBusMessage))
    );

    QDBusConnection::sessionBus().connect(
        "id.tuxnite.Manager1",
        "/id/tuxnite/Manager1",
        "id.tuxnite.Manager1",
        "SetupComplete",
        this,
        SLOT(onSetupComplete(QDBusMessage))
    );

    // Request initial state
    QTimer::singleShot(100, this, &TuxNiteDBusClient::requestInitialState);
}

void TuxNiteDBusClient::requestInitialState() {
    if (!m_connected) return;
    
    QDBusReply<QString> stateReply = m_interface->call("state");
    if (stateReply.isValid()) {
        emit stateChanged(stateReply.value());
    }
    
    QDBusReply<QString> healthReply = m_interface->call("health_json");
    if (healthReply.isValid()) {
        emit healthChanged(healthReply.value());
    }
}

void TuxNiteDBusClient::showNotification(const QString &title, const QString &message, bool isError) {
    // Could use QSystemTrayIcon::showMessage
    Q_UNUSED(title);
    Q_UNUSED(message);
    Q_UNUSED(isError);
}

// Async method implementations
void TuxNiteDBusClient::startAndroid() {
    if (!m_connected) return;
    m_interface->callWithCallback("StartAndroid", this, SLOT(onAsyncResult(QDBusMessage)));
}

void TuxNiteDBusClient::stopAndroid() {
    if (!m_connected) return;
    m_interface->callWithCallback("StopAndroid", this, SLOT(onAsyncResult(QDBusMessage)));
}

void TuxNiteDBusClient::restartAndroid() {
    if (!m_connected) return;
    m_interface->callWithCallback("RestartAndroid", this, SLOT(onAsyncResult(QDBusMessage)));
}

void TuxNiteDBusClient::launchFortnite() {
    if (!m_connected) return;
    m_interface->callWithCallback("LaunchFortnite", this, SLOT(onAsyncResult(QDBusMessage)));
}

void TuxNiteDBusClient::launchChrome() {
    if (!m_connected) return;
    m_interface->callWithCallback("LaunchChrome", this, SLOT(onAsyncResult(QDBusMessage)));
}

void TuxNiteDBusClient::openPlayStore() {
    if (!m_connected) return;
    m_interface->callWithCallback("OpenPlayStore", this, SLOT(onAsyncResult(QDBusMessage)));
}

void TuxNiteDBusClient::setResolution(int width, int height) {
    if (!m_connected) return;
    m_interface->callWithCallback("SetResolution", QVariantList() << width << height, this, SLOT(onAsyncResult(QDBusMessage)));
}

void TuxNiteDBusClient::setFpsLimit(int limit) {
    if (!m_connected) return;
    m_interface->callWithCallback("SetFpsLimit", QVariantList() << limit, this, SLOT(onAsyncResult(QDBusMessage)));
}

void TuxNiteDBusClient::setVsync(bool enabled) {
    if (!m_connected) return;
    // This would call a SetVsync method on the daemon
    Q_UNUSED(enabled);
}

void TuxNiteDBusClient::setDisplayMode(const QString &mode) {
    if (!m_connected) return;
    // This would call a SetDisplayMode method on the daemon
    Q_UNUSED(mode);
}

void TuxNiteDBusClient::setPerformanceProfile(const QString &profile) {
    if (!m_connected) return;
    m_interface->callWithCallback("SetPerformanceProfile", QVariantList() << profile, this, SLOT(onAsyncResult(QDBusMessage)));
}

void TuxNiteDBusClient::setGraphicsBackend(const QString &backend) {
    if (!m_connected) return;
    m_interface->callWithCallback("SetGraphicsBackend", QVariantList() << backend, this, SLOT(onAsyncResult(QDBusMessage)));
}

// Signal handlers
void TuxNiteDBusClient::onStateChanged(const QDBusMessage &msg) {
    if (msg.arguments().size() >= 1) {
        emit stateChanged(msg.arguments().at(0).toString());
    }
}

void TuxNiteDBusClient::onHealthChanged(const QDBusMessage &msg) {
    if (msg.arguments().size() >= 1) {
        emit healthChanged(msg.arguments().at(0).toString());
    }
}

void TuxNiteDBusClient::onError(const QDBusMessage &msg) {
    if (msg.arguments().size() >= 2) {
        emit error(msg.arguments().at(0).toString(), msg.arguments().at(1).toString());
    }
}

void TuxNiteDBusClient::onFortniteUpdateAvailable(const QDBusMessage &msg) {
    if (msg.arguments().size() >= 1) {
        emit fortniteUpdateAvailable(msg.arguments().at(0).toString());
    }
}

void TuxNiteDBusClient::onSetupProgress(const QDBusMessage &msg) {
    if (msg.arguments().size() >= 2) {
        emit setupProgress(msg.arguments().at(0).toString(), msg.arguments().at(1).toInt());
    }
}

void TuxNiteDBusClient::onSetupComplete(const QDBusMessage &msg) {
    if (msg.arguments().size() >= 1) {
        emit setupComplete(msg.arguments().at(0).toMap());
    }
}

void TuxNiteDBusClient::onAsyncResult(QDBusMessage msg) {
    if (msg.type() == QDBusMessage::ErrorMessage) {
        qWarning() << "D-Bus call failed:" << msg.errorMessage();
    }
}