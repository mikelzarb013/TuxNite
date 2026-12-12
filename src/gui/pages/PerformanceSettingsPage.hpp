// PerformanceSettingsPage.hpp
#ifndef PERFORMANCE_SETTINGS_PAGE_HPP
#define PERFORMANCE_SETTINGS_PAGE_HPP

#include <QWidget>
#include <QVBoxLayout>
#include <QComboBox>
#include <QSpinBox>
#include <QCheckBox>
#include <QGroupBox>
#include <QGridLayout>
#include <QLabel>

class PerformanceSettingsPage : public QWidget {
    Q_OBJECT

public:
    explicit PerformanceSettingsPage(QWidget *parent = nullptr);

signals:
    void profileChanged(const QString &profile);
    void gpuBackendChanged(const QString &backend);
    void cpuCoresChanged(int cores);
    void ramChanged(int mb);
    void cpuGovernorChanged(const QString &governor);
    void cpuEppChanged(const QString &epp);
    void translationBackendChanged(const QString &backend);
    void backgroundAppsLimitChanged(const QString &limit);

private:
    void setupUI();
    void setupPreset(const QString &preset);
    
    // Profile
    QComboBox *m_profileCombo = nullptr;
    
    // CPU
    QSpinBox *m_cpuCoresSpin = nullptr;
    QComboBox *m_cpuGovernorCombo = nullptr;
    QComboBox *m_cpuEppCombo = nullptr;
    
    // RAM
    QSpinBox *m_ramSpin = nullptr;
    
    // GPU
    QComboBox *m_gpuBackendCombo = nullptr;
    
    // Translation
    QComboBox *m_translationBackendCombo = nullptr;
    
    // Background apps
    QComboBox *m_backgroundAppsCombo = nullptr;
    
    // CPU Affinity (advanced)
    QLineEdit *m_cpuAffinityEdit = nullptr;
};

#endif // PERFORMANCE_SETTINGS_PAGE_HPP