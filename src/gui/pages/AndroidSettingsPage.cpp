// AndroidSettingsPage.cpp
#include "AndroidSettingsPage.hpp"
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QGridLayout>
#include <QLabel>
#include <QPushButton>
#include <QGroupBox>
#include <QProgressBar>
#include <QListWidget>
#include <QListWidgetItem>
#include <QLineEdit>
#include <QDebug>

AndroidSettingsPage::AndroidSettingsPage(QWidget *parent)
    : QWidget(parent) {
    setupUI();
}

void AndroidSettingsPage::setupUI() {
    auto *mainLayout = new QVBoxLayout(this);
    mainLayout->setContentsMargins(24, 24, 24, 24);
    mainLayout->setSpacing(20);

    // Title
    auto *titleLabel = new QLabel("Android Settings");
    titleLabel->setObjectName("titleLabel");
    mainLayout->addWidget(titleLabel);

    // Android Version
    auto *versionGroup = new QGroupBox("Android Version");
    auto *versionLayout = new QHBoxLayout(versionGroup);
    versionLayout->setContentsMargins(16, 24, 16, 16);

    m_androidVersionLabel = new QLabel("Android 13 (LineageOS 20)");
    m_androidVersionLabel->setStyleSheet("font-family: monospace; font-size: 16px; color: #ff6b35;");
    
    versionLayout->addWidget(m_androidVersionLabel);
    versionLayout->addStretch();

    mainLayout->addWidget(versionGroup);

    // Installed Applications
    auto *appsGroup = new QGroupBox("Installed Applications");
    auto *appsLayout = new QVBoxLayout(appsGroup);
    appsLayout->setContentsMargins(16, 24, 16, 16);
    appsLayout->setSpacing(12);

    auto *appsHeaderLayout = new QHBoxLayout();
    auto *appsLabel = new QLabel("Applications:");
    appsLabel->setStyleSheet("font-weight: 500;");
    
    m_refreshAppsBtn = new QPushButton("Refresh");
    connect(m_refreshAppsBtn, &QPushButton::clicked, this, &AndroidSettingsPage::refreshAppsRequested);
    
    appsHeaderLayout->addWidget(appsLabel);
    appsHeaderLayout->addStretch();
    appsHeaderLayout->addWidget(m_refreshAppsBtn);
    
    m_appsList = new QListWidget();
    m_appsList->setAlternatingRowColors(true);
    m_appsList->setSelectionMode(QAbstractItemView::SingleSelection);
    
    appsLayout->addLayout(appsHeaderLayout);
    appsLayout->addWidget(m_appsList);

    mainLayout->addWidget(appsGroup);

    // Storage
    auto *storageGroup = new QGroupBox("Storage");
    auto *storageLayout = new QVBoxLayout(storageGroup);
    storageLayout->setContentsMargins(16, 24, 16, 16);
    storageLayout->setSpacing(12);

    m_storageLabel = new QLabel("Storage: 0 GB / 0 GB");
    m_storageLabel->setStyleSheet("font-weight: 500;");
    
    m_storageBar = new QProgressBar();
    m_storageBar->setRange(0, 100);
    m_storageBar->setValue(0);
    m_storageBar->setTextVisible(true);
    
    storageLayout->addWidget(m_storageLabel);
    storageLayout->addWidget(m_storageBar);

    mainLayout->addWidget(storageGroup);

    // Network Configuration
    auto *networkGroup = new QGroupBox("Network Configuration");
    auto *networkLayout = new QGridLayout(networkGroup);
    networkLayout->setContentsMargins(16, 24, 16, 16);
    networkLayout->setSpacing(12);

    auto *dnsLabel = new QLabel("Custom DNS (comma-separated):");
    m_dnsEdit = new QLineEdit();
    m_dnsEdit->setPlaceholderText("1.1.1.1, 8.8.8.8");
    
    m_applyNetworkBtn = new QPushButton("Apply Network Settings");
    connect(m_applyNetworkBtn, &QPushButton::clicked, [this]() {
        // Apply DNS settings via D-Bus
    });

    networkLayout->addWidget(dnsLabel, 0, 0);
    networkLayout->addWidget(m_dnsEdit, 0, 1);
    networkLayout->addWidget(m_applyNetworkBtn, 1, 0, 1, 2);

    mainLayout->addWidget(networkGroup);

    // Google Services
    auto *googleGroup = new QGroupBox("Google Services");
    auto *googleLayout = new QGridLayout(googleGroup);
    googleLayout->setContentsMargins(16, 24, 16, 16);
    googleLayout->setSpacing(12);

    m_googleServicesStatus = new QLabel("Status: Checking...");
    m_googleServicesStatus->setStyleSheet("font-weight: 500;");
    
    m_certifyDeviceBtn = new QPushButton("Certify Device");
    connect(m_certifyDeviceBtn, &QPushButton::clicked, [this]() {
        // Trigger certification via D-Bus
    });
    
    m_openPlayStoreBtn = new QPushButton("Open Play Store");
    connect(m_openPlayStoreBtn, &QPushButton::clicked, [this]() {
        emit openPlayStoreRequested(); // Add this signal
    });

    googleLayout->addWidget(m_googleServicesStatus, 0, 0, 1, 2);
    googleLayout->addWidget(m_certifyDeviceBtn, 1, 0);
    googleLayout->addWidget(m_openPlayStoreBtn, 1, 1);

    mainLayout->addWidget(googleGroup);

    mainLayout->addStretch();
}

void AndroidSettingsPage::populateInstalledApps() {
    m_appsList->clear();
    // In real implementation, fetch from D-Bus
    // For now, add some sample items
    QStringList apps = {
        "Fortnite (com.epicgames.fortnite)",
        "Google Play Store (com.android.vending)",
        "Google Play Services (com.google.android.gms)",
        "Google Chrome (com.android.chrome)",
        "Android System WebView (com.google.android.webview)",
        "Settings (com.android.settings)",
        "Files (com.google.android.documentsui)"
    };
    
    for (const QString &app : apps) {
        auto *item = new QListWidgetItem(app);
        m_appsList->addItem(item);
    }
}