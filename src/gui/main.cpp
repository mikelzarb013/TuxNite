// main.cpp
#include "TuxNiteApplication.hpp"
#include "MainWindow.hpp"
#include <QCommandLineParser>
#include <QMessageBox>
#include <QDebug>

int main(int argc, char *argv[]) {
    TuxNiteApplication app(argc, argv);
    
    QCommandLineParser parser;
    parser.setApplicationDescription("TuxNite - Android Gaming Emulator");
    parser.addHelpOption();
    parser.addVersionOption();
    
    QCommandLineOption minimizeOption("minimize", "Start minimized to system tray");
    parser.addOption(minimizeOption);
    
    parser.process(app);
    
    // Check if running on Wayland
    if (qEnvironmentVariableIsEmpty("WAYLAND_DISPLAY") && qEnvironmentVariableIsEmpty("XDG_SESSION_TYPE")) {
        qWarning() << "Warning: Not running on Wayland. TuxNite requires Wayland for optimal performance.";
    }
    
    // Create main window
    MainWindow mainWindow;
    
    // Connect quit signal
    QObject::connect(&app, &TuxNiteApplication::quitRequested, [&mainWindow]() {
        mainWindow.show();
        mainWindow.raise();
        mainWindow.activateWindow();
    });
    
    if (parser.isSet(minimizeOption)) {
        // Start minimized to tray
    } else {
        mainWindow.show();
    }
    
    return app.exec();
}