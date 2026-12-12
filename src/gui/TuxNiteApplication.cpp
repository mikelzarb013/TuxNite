// TuxNiteApplication.cpp
#include "TuxNiteApplication.hpp"
#include "MainWindow.hpp"
#include <QIcon>
#include <QAction>
#include <QDebug>

TuxNiteApplication::TuxNiteApplication(int &argc, char **argv)
    : QApplication(argc, argv) {
    setApplicationName("TuxNite");
    setApplicationDisplayName("TuxNite");
    setApplicationVersion("1.0.0");
    setOrganizationName("TuxNite Project");
    setOrganizationDomain("tuxnite.org");
    setWindowIcon(QIcon(":/icons/tuxnite.svg"));
    
    setupSystemTray();
}

TuxNiteApplication::~TuxNiteApplication() = default;

void TuxNiteApplication::setupSystemTray() {
    m_trayIcon = std::make_unique<QSystemTrayIcon>(this);
    m_trayIcon->setIcon(QIcon(":/icons/tuxnite.svg"));
    m_trayIcon->setToolTip("TuxNite - Android Gaming Emulator");
    
    m_trayMenu = std::make_unique<QMenu>();
    
    auto showAction = m_trayMenu->addAction("Show Dashboard");
    connect(showAction, &QAction::triggered, this, &TuxNiteApplication::showMainWindow);
    
    m_trayMenu->addSeparator();
    
    auto startAction = m_trayMenu->addAction("Start Android");
    connect(startAction, &QAction::triggered, []() {
        // Will be connected to MainWindow::startAndroid
    });
    
    auto stopAction = m_trayMenu->addAction("Stop Android");
    connect(stopAction, &QAction::triggered, []() {
        // Will be connected to MainWindow::stopAndroid
    });
    
    m_trayMenu->addSeparator();
    
    auto fortniteAction = m_trayMenu->addAction("Launch Fortnite");
    connect(fortniteAction, &QAction::triggered, []() {
        // Will be connected to MainWindow::launchFortnite
    });
    
    m_trayMenu->addSeparator();
    
    auto quitAction = m_trayMenu->addAction("Quit");
    connect(quitAction, &QAction::triggered, this, &TuxNiteApplication::onQuitAction);
    
    m_trayIcon->setContextMenu(m_trayMenu.get());
    connect(m_trayIcon.get(), &QSystemTrayIcon::activated, this, &TuxNiteApplication::onTrayActivated);
    
    m_trayIcon->show();
}

void TuxNiteApplication::showMainWindow() {
    emit quitRequested(); // Signal to main to show window
}

void TuxNiteApplication::hideMainWindow() {
    m_mainWindowVisible = false;
}

void TuxNiteApplication::onTrayActivated(QSystemTrayIcon::ActivationReason reason) {
    if (reason == QSystemTrayIcon::Trigger || reason == QSystemTrayIcon::DoubleClick) {
        showMainWindow();
    }
}

void TuxNiteApplication::onQuitAction() {
    quit();
}