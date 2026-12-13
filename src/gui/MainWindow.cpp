// MainWindow.cpp
#include "MainWindow.hpp"
#include "DashboardPage.hpp"
#include "DisplaySettingsPage.hpp"
#include "PerformanceSettingsPage.hpp"
#include "AndroidSettingsPage.hpp"
#include "MonitoringPage.hpp"
#include "TuxNiteDBusClient.hpp"
#include "ConfigManager.hpp"
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QSplitter>
#include <QLabel>
#include <QMessageBox>
#include <QCloseEvent>
#include <QSettings>
#include <QDebug>

MainWindow::MainWindow(QWidget *parent)
    : QMainWindow(parent) {
    setWindowTitle("TuxNite - Android Gaming Emulator");
    setMinimumSize(1200, 800);
    resize(1400, 900);
    
    setupUI();
    setupNavigation();
    setupDBus();
    setupConnections();
    applyTheme();
    
    // Load window geometry
    QSettings settings;
    restoreGeometry(settings.value("window/geometry").toByteArray());
    restoreState(settings.value("window/state").toByteArray());
}

MainWindow::~MainWindow() {
    QSettings settings;
    settings.setValue("window/geometry", saveGeometry());
    settings.setValue("window/state", saveState());
}

void MainWindow::setupUI() {
    // Central widget with splitter
    auto *centralWidget = new QWidget(this);
    auto *mainLayout = new QHBoxLayout(centralWidget);
    mainLayout->setContentsMargins(0, 0, 0, 0);
    mainLayout->setSpacing(0);
    
    // Navigation sidebar
    m_navigationList = new QListWidget();
    m_navigationList->setFixedWidth(240);
    m_navigationList->setObjectName("navigationList");
    
    QStringList pages = {
        "Dashboard",
        "Display Settings",
        "Performance Settings",
        "Android Settings",
        "Monitoring"
    };
    
    for (const QString &page : pages) {
        m_navigationList->addItem(page);
    }
    m_navigationList->setCurrentRow(0);
    
    // Stacked widget for pages
    m_stackedWidget = new QStackedWidget();
    
    m_dashboardPage = new DashboardPage(this);
    m_displaySettingsPage = new DisplaySettingsPage(this);
    m_performanceSettingsPage = new PerformanceSettingsPage(this);
    m_androidSettingsPage = new AndroidSettingsPage(this);
    m_monitoringPage = new MonitoringPage(this);
    
    m_stackedWidget->addWidget(m_dashboardPage);
    m_stackedWidget->addWidget(m_displaySettingsPage);
    m_stackedWidget->addWidget(m_performanceSettingsPage);
    m_stackedWidget->addWidget(m_androidSettingsPage);
    m_stackedWidget->addWidget(m_monitoringPage);
    
    // Splitter
    auto *splitter = new QSplitter(Qt::Horizontal);
    splitter->addWidget(m_navigationList);
    splitter->addWidget(m_stackedWidget);
    splitter->setStretchFactor(0, 0);
    splitter->setStretchFactor(1, 1);
    splitter->setHandleWidth(1);
    splitter->setChildrenCollapsible(false);
    
    mainLayout->addWidget(splitter);
    setCentralWidget(centralWidget);
}

void MainWindow::setupNavigation() {
    connect(m_navigationList, &QListWidget::currentRowChanged, 
            m_stackedWidget, &QStackedWidget::setCurrentIndex);
}

void MainWindow::setupDBus() {
    m_dbusClient = new TuxNiteDBusClient(this);
    m_configManager = new ConfigManager(this);
    
    // Connect D-Bus signals
    connect(m_dbusClient, &TuxNiteDBusClient::stateChanged, this, &MainWindow::onStateChanged);
    connect(m_dbusClient, &TuxNiteDBusClient::healthChanged, this, &MainWindow::onHealthChanged);
    connect(m_dbusClient, &TuxNiteDBusClient::error, this, &MainWindow::onError);
    connect(m_dbusClient, &TuxNiteDBusClient::fortniteUpdateAvailable, this, &MainWindow::onFortniteUpdateAvailable);
    connect(m_dbusClient, &TuxNiteDBusClient::setupProgress, this, &MainWindow::onSetupProgress);
    connect(m_dbusClient, &TuxNiteDBusClient::setupComplete, this, &MainWindow::onSetupComplete);
    
    // Initial state request
    QTimer::singleShot(100, [this]() {
        m_dbusClient->requestInitialState();
    });
}

void MainWindow::setupConnections() {
    // Dashboard page signals
    connect(m_dashboardPage, &DashboardPage::startRequested, this, &MainWindow::startAndroid);
    connect(m_dashboardPage, &DashboardPage::stopRequested, this, &MainWindow::stopAndroid);
    connect(m_dashboardPage, &DashboardPage::restartRequested, this, &MainWindow::restartAndroid);
    connect(m_dashboardPage, &DashboardPage::setupRequested, this, &MainWindow::runFirstTimeSetup);
    connect(m_dashboardPage, &DashboardPage::launchFortniteRequested, this, &MainWindow::launchFortnite);
    connect(m_dashboardPage, &DashboardPage::launchChromeRequested, this, &MainWindow::launchChrome);
    connect(m_dashboardPage, &DashboardPage::openPlayStoreRequested, this, &MainWindow::openPlayStore);
    
    // Display settings
    connect(m_displaySettingsPage, &DisplaySettingsPage::resolutionChanged, 
            [this](int w, int h) { m_dbusClient->setResolution(w, h); });
    connect(m_displaySettingsPage, &DisplaySettingsPage::fpsLimitChanged,
            [this](int limit) { m_dbusClient->setFpsLimit(limit); });
    connect(m_displaySettingsPage, &DisplaySettingsPage::vsyncChanged,
            [this](bool enabled) { m_dbusClient->setVsync(enabled); });
    connect(m_displaySettingsPage, &DisplaySettingsPage::modeChanged,
            [this](const QString &mode) { m_dbusClient->setDisplayMode(mode); });
    
    // Performance settings
    connect(m_performanceSettingsPage, &PerformanceSettingsPage::profileChanged,
            [this](const QString &profile) { m_dbusClient->setPerformanceProfile(profile); });
    connect(m_performanceSettingsPage, &PerformanceSettingsPage::gpuBackendChanged,
            [this](const QString &backend) { m_dbusClient->setGraphicsBackend(backend); });
}

void MainWindow::applyTheme() {
    // Dark gaming theme
    setStyleSheet(R"(
        QMainWindow {
            background-color: #1a1a2e;
            color: #eaeaea;
        }
        #navigationList {
            background-color: #16213e;
            border: none;
            border-right: 1px solid #0f3460;
            font-size: 14px;
            padding: 10px;
        }
        #navigationList::item {
            padding: 12px 16px;
            border-radius: 6px;
            margin: 2px 4px;
        }
        #navigationList::item:selected {
            background-color: #ff6b35;
            color: white;
        }
        #navigationList::item:hover:!selected {
            background-color: #1f4068;
        }
        QStackedWidget {
            background-color: #1a1a2e;
            border: none;
        }
        QPushButton {
            background-color: #0f3460;
            color: #eaeaea;
            border: 1px solid #1f4068;
            border-radius: 6px;
            padding: 10px 20px;
            font-size: 13px;
            font-weight: 500;
        }
        QPushButton:hover {
            background-color: #1f4068;
            border-color: #ff6b35;
        }
        QPushButton:pressed {
            background-color: #ff6b35;
        }
        QPushButton:disabled {
            background-color: #16213e;
            color: #666;
            border-color: #1f4068;
        }
        QPushButton#primaryButton {
            background-color: #ff6b35;
            border-color: #ff6b35;
        }
        QPushButton#primaryButton:hover {
            background-color: #ff8550;
        }
        QLabel {
            color: #eaeaea;
        }
        QLabel#titleLabel {
            font-size: 24px;
            font-weight: 600;
            color: #ff6b35;
        }
        QLabel#sectionLabel {
            font-size: 16px;
            font-weight: 500;
            color: #eaeaea;
            margin-top: 16px;
        }
        QComboBox {
            background-color: #16213e;
            color: #eaeaea;
            border: 1px solid #1f4068;
            border-radius: 4px;
            padding: 8px 12px;
            min-width: 150px;
        }
        QComboBox:hover {
            border-color: #ff6b35;
        }
        QComboBox::drop-down {
            border: none;
            width: 20px;
        }
        QSpinBox, QDoubleSpinBox {
            background-color: #16213e;
            color: #eaeaea;
            border: 1px solid #1f4068;
            border-radius: 4px;
            padding: 6px 10px;
        }
        QSpinBox:hover, QDoubleSpinBox:hover {
            border-color: #ff6b35;
        }
        QCheckBox {
            color: #eaeaea;
            spacing: 8px;
        }
        QCheckBox::indicator {
            width: 18px;
            height: 18px;
            border: 1px solid #1f4068;
            border-radius: 3px;
            background-color: #16213e;
        }
        QCheckBox::indicator:checked {
            background-color: #ff6b35;
            border-color: #ff6b35;
        }
        QSlider::groove:horizontal {
            background: #16213e;
            height: 6px;
            border-radius: 3px;
        }
        QSlider::handle:horizontal {
            background: #ff6b35;
            width: 18px;
            height: 18px;
            border-radius: 9px;
            margin: -6px 0;
        }
        QProgressBar {
            background-color: #16213e;
            border: 1px solid #1f4068;
            border-radius: 4px;
            text-align: center;
            color: #eaeaea;
        }
        QProgressBar::chunk {
            background-color: #ff6b35;
            border-radius: 3px;
        }
        QGroupBox {
            color: #eaeaea;
            border: 1px solid #1f4068;
            border-radius: 6px;
            margin-top: 12px;
            padding-top: 16px;
            font-weight: 500;
        }
        QGroupBox::title {
            subcontrol-origin: margin;
            left: 12px;
            padding: 0 6px;
            color: #ff6b35;
        }
        QScrollArea {
            border: none;
            background-color: transparent;
        }
        QScrollBar:vertical {
            background: #16213e;
            width: 10px;
            border: none;
        }
        QScrollBar::handle:vertical {
            background: #1f4068;
            border-radius: 5px;
            min-height: 30px;
        }
        QScrollBar::handle:vertical:hover {
            background: #ff6b35;
        }
        QToolTip {
            background-color: #16213e;
            color: #eaeaea;
            border: 1px solid #1f4068;
            border-radius: 4px;
        }
    )");
}

void MainWindow::updateStatusDisplay(const QString &state) {
    if (m_dashboardPage) {
        m_dashboardPage->updateStatus(state);
    }
    
    // Update window title
    QString title = "TuxNite";
    if (state != "Stopped") {
        title += " - " + state;
    }
    setWindowTitle(title);
}

void MainWindow::updateHealthDisplay(const QString &healthJson) {
    if (m_dashboardPage) {
        m_dashboardPage->updateHealth(healthJson);
    }
    if (m_monitoringPage) {
        m_monitoringPage->updateHealth(healthJson);
    }
}

void MainWindow::showNotification(const QString &title, const QString &message, bool isError) {
    if (m_dbusClient && m_dbusClient->isSystemTrayAvailable()) {
        m_dbusClient->showNotification(title, message, isError);
    }
}

// Slot implementations
void MainWindow::startAndroid() {
    m_dbusClient->startAndroid();
}

void MainWindow::stopAndroid() {
    m_dbusClient->stopAndroid();
}

void MainWindow::restartAndroid() {
    m_dbusClient->restartAndroid();
}

void MainWindow::launchFortnite() {
    m_dbusClient->launchFortnite();
}

void MainWindow::launchChrome() {
    m_dbusClient->launchChrome();
}

void MainWindow::openPlayStore() {
    m_dbusClient->openPlayStore();
}

void MainWindow::runFirstTimeSetup() {
    m_dbusClient->runFirstTimeSetup();
}

void MainWindow::onStateChanged(const QString &state) {
    updateStatusDisplay(state);
}

void MainWindow::onHealthChanged(const QString &healthJson) {
    updateHealthDisplay(healthJson);
}

void MainWindow::onError(const QString &errorName, const QString &message) {
    showNotification("TuxNite Error: " + errorName, message, true);
    qWarning() << "TuxNite Error:" << errorName << "-" << message;
}

void MainWindow::onFortniteUpdateAvailable(const QString &version) {
    showNotification("Fortnite Update", "New version available: " + version);
}

void MainWindow::onSetupProgress(const QString &step, int progress) {
    if (m_dashboardPage) {
        m_dashboardPage->updateSetupProgress(step, progress);
    }
}

void MainWindow::onSetupComplete(const QVariantMap &report) {
    showNotification("Setup Complete", "TuxNite first-time setup completed successfully!");
    if (m_dashboardPage) {
        m_dashboardPage->setupCompleted();
    }
}

void MainWindow::closeEvent(QCloseEvent *event) {
    // Minimize to tray instead of closing
    if (m_dbusClient && m_dbusClient->isSystemTrayAvailable()) {
        hide();
        event->ignore();
    } else {
        event->accept();
    }
}