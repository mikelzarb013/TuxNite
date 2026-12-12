// TuxNiteApplication.hpp
#ifndef TUXNITE_APPLICATION_HPP
#define TUXNITE_APPLICATION_HPP

#include <QApplication>
#include <QSystemTrayIcon>
#include <QMenu>
#include <memory>

class TuxNiteApplication : public QApplication {
    Q_OBJECT

public:
    explicit TuxNiteApplication(int &argc, char **argv);
    ~TuxNiteApplication() override;

    void setupSystemTray();
    void showMainWindow();
    void hideMainWindow();

signals:
    void quitRequested();

private slots:
    void onTrayActivated(QSystemTrayIcon::ActivationReason reason);
    void onQuitAction();

private:
    std::unique_ptr<QSystemTrayIcon> m_trayIcon;
    std::unique_ptr<QMenu> m_trayMenu;
    bool m_mainWindowVisible = false;
};

#endif // TUXNITE_APPLICATION_HPP