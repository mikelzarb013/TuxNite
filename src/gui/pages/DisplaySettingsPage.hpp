// DisplaySettingsPage.hpp
#ifndef DISPLAY_SETTINGS_PAGE_HPP
#define DISPLAY_SETTINGS_PAGE_HPP

#include <QWidget>
#include <QVBoxLayout>
#include <QComboBox>
#include <QSpinBox>
#include <QCheckBox>
#include <QSlider>
#include <QGroupBox>
#include <QGridLayout>
#include <QLabel>

class DisplaySettingsPage : public QWidget {
    Q_OBJECT

public:
    explicit DisplaySettingsPage(QWidget *parent = nullptr);

signals:
    void resolutionChanged(int width, int height);
    void fpsLimitChanged(int limit);
    void vsyncChanged(bool enabled);
    void modeChanged(const QString &mode);
    void refreshRateChanged(int rate);
    void scalingChanged(double scaling);

private:
    void setupUI();
    void populateResolutionPresets();
    
    // Resolution
    QComboBox *m_resolutionPresetCombo = nullptr;
    QSpinBox *m_customWidthSpin = nullptr;
    QSpinBox *m_customHeightSpin = nullptr;
    QCheckBox *m_customResolutionCheck = nullptr;
    
    // Refresh rate
    QComboBox *m_refreshRateCombo = nullptr;
    
    // FPS
    QSpinBox *m_fpsLimitSpin = nullptr;
    QCheckBox *m_vsyncCheck = nullptr;
    QCheckBox *m_framePacingCheck = nullptr;
    
    // Display mode
    QComboBox *m_displayModeCombo = nullptr;
    
    // Scaling
    QSlider *m_scalingSlider = nullptr;
    QLabel *m_scalingLabel = nullptr;
};

#endif // DISPLAY_SETTINGS_PAGE_HPP