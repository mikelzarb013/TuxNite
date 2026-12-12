// DashboardPage.cpp
#include "DashboardPage.hpp"
#include "StatusCard.hpp"
#include "PerformanceProfileSelector.hpp"
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QGridLayout>
#include <QLabel>
#include <QPushButton>
#include <QProgressBar>
#include <QGroupBox>
#include <QJsonDocument>
#include <QJsonObject>
#include <QDebug>

DashboardPage::DashboardPage(QWidget *parent)
    : QWidget(parent) {
    setupUI();
}

void DashboardPage::setupUI() {
    auto *mainLayout = new QVBoxLayout(this);
    mainLayout->setContentsMargins(24, 24, 24, 24);
    mainLayout->setSpacing(20);

    // Title
    auto *titleLabel = new QLabel("Dashboard");
    titleLabel->setObjectName("titleLabel");
    mainLayout->addWidget(titleLabel);

    // Status section
    auto *statusGroup = new QGroupBox("Android Status");
    auto *statusLayout = new QGridLayout(statusGroup);
    statusLayout->setContentsMargins(16, 24, 16, 16);
    statusLayout->setSpacing(12);

    m_statusLabel = new QLabel("Status:");
    m_statusLabel->setStyleSheet("font-weight: 500;");
    m_statusValue = new QLabel("Unknown");
    m_statusValue->setStyleSheet("font-size: 18px; font-weight: 600; color: #ff6b35;");
    
    statusLayout->addWidget(m_statusLabel, 0, 0);
    statusLayout->addWidget(m_statusValue, 0, 1);

    // Setup progress (hidden by default)
    m_setupProgressBar = new QProgressBar();
    m_setupProgressBar->setRange(0, 100);
    m_setupProgressBar->setValue(0);
    m_setupProgressBar->setTextVisible(true);
    m_setupProgressBar->setFormat("%p%");
    m_setupProgressBar->hide();
    
    m_setupStepLabel = new QLabel("");
    m_setupStepLabel->setStyleSheet("color: #888; font-size: 12px;");
    m_setupStepLabel->hide();

    statusLayout->addWidget(m_setupProgressBar, 1, 0, 1, 2);
    statusLayout->addWidget(m_setupStepLabel, 2, 0, 1, 2);

    mainLayout->addWidget(statusGroup);

    // Quick actions
    auto *actionsGroup = new QGroupBox("Quick Actions");
    auto *actionsLayout = new QGridLayout(actionsGroup);
    actionsLayout->setContentsMargins(16, 24, 16, 16);
    actionsLayout->setSpacing(12);

    m_startBtn = new QPushButton("Start Android");
    m_startBtn->setObjectName("primaryButton");
    m_startBtn->setMinimumHeight(44);
    connect(m_startBtn, &QPushButton::clicked, this, &DashboardPage::startRequested);

    m_stopBtn = new QPushButton("Stop Android");
    m_stopBtn->setMinimumHeight(44);
    m_stopBtn->setEnabled(false);
    connect(m_stopBtn, &QPushButton::clicked, this, &DashboardPage::stopRequested);

    m_restartBtn = new QPushButton("Restart Android");
    m_restartBtn->setMinimumHeight(44);
    m_restartBtn->setEnabled(false);
    connect(m_restartBtn, &QPushButton::clicked, this, &DashboardPage::restartRequested);

    m_fortniteBtn = new QPushButton("Launch Fortnite");
    m_fortniteBtn->setMinimumHeight(44);
    m_fortniteBtn->setEnabled(false);
    connect(m_fortniteBtn, &QPushButton::clicked, this, &DashboardPage::launchFortniteRequested);

    m_chromeBtn = new QPushButton("Launch Chrome");
    m_chromeBtn->setMinimumHeight(44);
    m_chromeBtn->setEnabled(false);
    connect(m_chromeBtn, &QPushButton::clicked, this, &DashboardPage::launchChromeRequested);

    m_playStoreBtn = new QPushButton("Open Play Store");
    m_playStoreBtn->setMinimumHeight(44);
    m_playStoreBtn->setEnabled(false);
    connect(m_playStoreBtn, &QPushButton::clicked, this, &DashboardPage::openPlayStoreRequested);

    m_setupBtn = new QPushButton("Run First-Time Setup");
    m_setupBtn->setMinimumHeight(44);
    connect(m_setupBtn, &QPushButton::clicked, [this]() {
        emit setupRequested(); // We'll add this signal
    });

    actionsLayout->addWidget(m_startBtn, 0, 0);
    actionsLayout->addWidget(m_stopBtn, 0, 1);
    actionsLayout->addWidget(m_restartBtn, 0, 2);
    actionsLayout->addWidget(m_fortniteBtn, 1, 0);
    actionsLayout->addWidget(m_chromeBtn, 1, 1);
    actionsLayout->addWidget(m_playStoreBtn, 1, 2);
    actionsLayout->addWidget(m_setupBtn, 2, 0, 1, 3);

    mainLayout->addWidget(actionsGroup);

    // Performance profile selector
    auto *profileGroup = new QGroupBox("Performance Profile");
    auto *profileLayout = new QHBoxLayout(profileGroup);
    profileLayout->setContentsMargins(16, 24, 16, 16);
    
    m_profileSelector = new PerformanceProfileSelector(this);
    connect(m_profileSelector, &PerformanceProfileSelector::profileChanged,
            [this](const QString &profile) {
                emit profileChanged(profile); // We'll add this signal
            });
    profileLayout->addWidget(m_profileSelector);
    profileLayout->addStretch();

    mainLayout->addWidget(profileGroup);

    // Graphics backend display
    auto *gpuGroup = new QGroupBox("Graphics Backend");
    auto *gpuLayout = new QHBoxLayout(gpuGroup);
    gpuLayout->setContentsMargins(16, 24, 16, 16);
    
    m_graphicsBackendLabel = new QLabel("Active Backend:");
    m_graphicsBackendLabel->setStyleSheet("font-weight: 500;");
    m_graphicsBackendValue = new QLabel("Detecting...");
    m_graphicsBackendValue->setStyleSheet("font-family: monospace; color: #ff6b35;");
    
    gpuLayout->addWidget(m_graphicsBackendLabel);
    gpuLayout->addWidget(m_graphicsBackendValue);
    gpuLayout->addStretch();

    mainLayout->addWidget(gpuGroup);

    // System info
    auto *sysGroup = new QGroupBox("System Information");
    auto *sysLayout = new QGridLayout(sysGroup);
    sysLayout->setContentsMargins(16, 24, 16, 16);
    sysLayout->setSpacing(8);

    m_systemInfoLabel = new QLabel("Loading system info...");
    m_systemInfoLabel->setStyleSheet("font-family: monospace; font-size: 12px; color: #aaa;");
    m_systemInfoLabel->setWordWrap(true);
    sysLayout->addWidget(m_systemInfoLabel, 0, 0);

    mainLayout->addWidget(sysGroup);

    mainLayout->addStretch();
}

void DashboardPage::updateStatus(const QString &state) {
    m_statusValue->setText(state);
    
    bool running = (state == "Running");
    bool starting = (state == "Starting");
    bool error = (state == "Error");
    
    m_startBtn->setEnabled(!running && !starting);
    m_stopBtn->setEnabled(running);
    m_restartBtn->setEnabled(running);
    m_fortniteBtn->setEnabled(running);
    m_chromeBtn->setEnabled(running);
    m_playStoreBtn->setEnabled(running);
    
    // Update status color
    QString color = "#888";
    if (running) color = "#4ade80";
    else if (starting) color = "#fbbf24";
    else if (error) color = "#f87171";
    else color = "#f87171";
    
    m_statusValue->setStyleSheet(QString("font-size: 18px; font-weight: 600; color: %1;").arg(color));
}

void DashboardPage::updateHealth(const QString &healthJson) {
    QJsonDocument doc = QJsonDocument::fromJson(healthJson.toUtf8());
    if (!doc.isObject()) return;
    
    QJsonObject obj = doc.object();
    
    QString info = QString(
        "Session: %1\n"
        "Container: %2\n"
        "Composer HAL: %3\n"
        "Composer Connection: %4\n"
        "Android Boot: %5\n"
        "Network: %6"
    ).arg(obj.value("session_running").toBool() ? "✓ Running" : "✗ Stopped")
     .arg(obj.value("container_running").toBool() ? "✓ Running" : "✗ Stopped")
     .arg(obj.value("composer_hal_alive").toBool() ? "✓ Alive" : "✗ Dead")
     .arg(obj.value("composer_connection_fresh").toBool() ? "✓ Fresh" : "✗ Stale")
     .arg(obj.value("android_boot_completed").toBool() ? "✓ Complete" : "✗ Incomplete")
     .arg(obj.value("ip_assigned").toBool() ? "✓ Connected" : "✗ No IP");
    
    m_systemInfoLabel->setText(info);
}

void DashboardPage::updateSetupProgress(const QString &step, int progress) {
    m_setupProgressBar->show();
    m_setupStepLabel->show();
    m_setupProgressBar->setValue(progress);
    m_setupStepLabel->setText(step);
    
    m_setupBtn->setEnabled(false);
    m_setupBtn->setText(QString("Setting up... %1%").arg(progress));
}

void DashboardPage::setupCompleted() {
    m_setupProgressBar->hide();
    m_setupStepLabel->hide();
    m_setupBtn->setEnabled(true);
    m_setupBtn->setText("Run First-Time Setup");
    
    // Refresh status
    // The state will be updated via stateChanged signal
}