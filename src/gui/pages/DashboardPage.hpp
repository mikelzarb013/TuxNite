// DashboardPage.hpp
#ifndef DASHBOARD_PAGE_HPP
#define DASHBOARD_PAGE_HPP

#include <QWidget>
#include <QVBoxLayout>
#include <QLabel>
#include <QPushButton>
#include <QProgressBar>
#include <QComboBox>
#include <QGroupBox>
#include <QGridLayout>

class StatusCard;
class PerformanceProfileSelector;

class DashboardPage : public QWidget {
    Q_OBJECT

public:
    explicit DashboardPage(QWidget *parent = nullptr);

signals:
    void startRequested();
    void stopRequested();
    void restartRequested();
    void launchFortniteRequested();
    void launchChromeRequested();
    void openPlayStoreRequested();
    void setupRequested();
    void profileChanged(const QString &profile);

public slots:
    void updateStatus(const QString &state);
    void updateHealth(const QString &healthJson);
    void updateSetupProgress(const QString &step, int progress);
    void setupCompleted();

private:
    void setupUI();
    
    // Status section
    QLabel *m_statusLabel = nullptr;
    QLabel *m_statusValue = nullptr;
    QProgressBar *m_setupProgressBar = nullptr;
    QLabel *m_setupStepLabel = nullptr;
    
    // Quick actions
    QPushButton *m_startBtn = nullptr;
    QPushButton *m_stopBtn = nullptr;
    QPushButton *m_restartBtn = nullptr;
    QPushButton *m_fortniteBtn = nullptr;
    QPushButton *m_chromeBtn = nullptr;
    QPushButton *m_playStoreBtn = nullptr;
    QPushButton *m_setupBtn = nullptr;
    
    // Performance profile
    PerformanceProfileSelector *m_profileSelector = nullptr;
    
    // Graphics backend display
    QLabel *m_graphicsBackendLabel = nullptr;
    QLabel *m_graphicsBackendValue = nullptr;
    
    // System info
    QLabel *m_systemInfoLabel = nullptr;
};

#endif // DASHBOARD_PAGE_HPP