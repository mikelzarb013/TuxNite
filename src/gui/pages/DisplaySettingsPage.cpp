// DisplaySettingsPage.cpp
#include "DisplaySettingsPage.hpp"
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QGridLayout>
#include <QLabel>
#include <QComboBox>
#include <QSpinBox>
#include <QCheckBox>
#include <QSlider>
#include <QGroupBox>
#include <QDebug>

DisplaySettingsPage::DisplaySettingsPage(QWidget *parent)
    : QWidget(parent) {
    setupUI();
    populateResolutionPresets();
}

void DisplaySettingsPage::setupUI() {
    auto *mainLayout = new QVBoxLayout(this);
    mainLayout->setContentsMargins(24, 24, 24, 24);
    mainLayout->setSpacing(20);

    // Title
    auto *titleLabel = new QLabel("Display Settings");
    titleLabel->setObjectName("titleLabel");
    mainLayout->addWidget(titleLabel);

    // Resolution
    auto *resGroup = new QGroupBox("Resolution");
    auto *resLayout = new QGridLayout(resGroup);
    resLayout->setContentsMargins(16, 24, 16, 16);
    resLayout->setSpacing(12);

    // Preset selector
    auto *presetLabel = new QLabel("Preset:");
    m_resolutionPresetCombo = new QComboBox();
    connect(m_resolutionPresetCombo, QOverload<int>::of(&QComboBox::currentIndexChanged),
            [this](int index) {
                if (index >= 0) {
                    QString text = m_resolutionPresetCombo->itemText(index);
                    if (text != "Custom") {
                        // Parse preset (e.g., "1080p (1920x1080)")
                        int start = text.indexOf('(') + 1;
                        int end = text.indexOf(')');
                        if (start > 0 && end > start) {
                            QString res = text.mid(start, end - start); // "1920x1080"
                            auto parts = res.split('x');
                            if (parts.size() == 2) {
                                int w = parts[0].toInt();
                                int h = parts[1].toInt();
                                m_customWidthSpin->setValue(w);
                                m_customHeightSpin->setValue(h);
                                emit resolutionChanged(w, h);
                            }
                        }
                    }
                }
            });

    resLayout->addWidget(presetLabel, 0, 0);
    resLayout->addWidget(m_resolutionPresetCombo, 0, 1);

    // Custom resolution
    m_customResolutionCheck = new QCheckBox("Custom Resolution");
    connect(m_customResolutionCheck, &QCheckBox::toggled, [this](bool checked) {
        m_customWidthSpin->setEnabled(checked);
        m_customHeightSpin->setEnabled(checked);
        m_resolutionPresetCombo->setEnabled(!checked);
        if (checked) {
            emit resolutionChanged(m_customWidthSpin->value(), m_customHeightSpin->value());
        }
    });

    auto *widthLabel = new QLabel("Width:");
    m_customWidthSpin = new QSpinBox();
    m_customWidthSpin->setRange(640, 7680);
    m_customWidthSpin->setValue(1920);
    m_customWidthSpin->setEnabled(false);
    connect(m_customWidthSpin, QOverload<int>::of(&QSpinBox::valueChanged),
            [this](int w) {
                if (m_customResolutionCheck->isChecked()) {
                    emit resolutionChanged(w, m_customHeightSpin->value());
                }
            });

    auto *heightLabel = new QLabel("Height:");
    m_customHeightSpin = new QSpinBox();
    m_customHeightSpin->setRange(480, 4320);
    m_customHeightSpin->setValue(1080);
    m_customHeightSpin->setEnabled(false);
    connect(m_customHeightSpin, QOverload<int>::of(&QSpinBox::valueChanged),
            [this](int h) {
                if (m_customResolutionCheck->isChecked()) {
                    emit resolutionChanged(m_customWidthSpin->value(), h);
                }
            });

    resLayout->addWidget(m_customResolutionCheck, 1, 0, 1, 2);
    resLayout->addWidget(widthLabel, 2, 0);
    resLayout->addWidget(m_customWidthSpin, 2, 1);
    resLayout->addWidget(heightLabel, 3, 0);
    resLayout->addWidget(m_customHeightSpin, 3, 1);

    mainLayout->addWidget(resGroup);

    // Refresh Rate
    auto *refreshGroup = new QGroupBox("Refresh Rate");
    auto *refreshLayout = new QHBoxLayout(refreshGroup);
    refreshLayout->setContentsMargins(16, 24, 16, 16);

    auto *refreshLabel = new QLabel("Refresh Rate:");
    m_refreshRateCombo = new QComboBox();
    m_refreshRateCombo->addItems({"60", "75", "90", "120", "144", "165", "240", "360", "Custom"});
    m_refreshRateCombo->setCurrentText("144");
    connect(m_refreshRateCombo, QOverload<int>::of(&QComboBox::currentIndexChanged),
            [this](int index) {
                if (index >= 0 && index < m_refreshRateCombo->count() - 1) {
                    emit refreshRateChanged(m_refreshRateCombo->itemText(index).toInt());
                }
            });

    refreshLayout->addWidget(refreshLabel);
    refreshLayout->addWidget(m_refreshRateCombo);
    refreshLayout->addStretch();

    mainLayout->addWidget(refreshGroup);

    // FPS Configuration
    auto *fpsGroup = new QGroupBox("FPS Configuration");
    auto *fpsLayout = new QGridLayout(fpsGroup);
    fpsLayout->setContentsMargins(16, 24, 16, 16);
    fpsLayout->setSpacing(12);

    auto *fpsLabel = new QLabel("FPS Limit (0 = Uncapped):");
    m_fpsLimitSpin = new QSpinBox();
    m_fpsLimitSpin->setRange(0, 360);
    m_fpsLimitSpin->setValue(0);
    m_fpsLimitSpin->setSpecialValueText("Uncapped");
    connect(m_fpsLimitSpin, QOverload<int>::of(&QSpinBox::valueChanged),
            this, &DisplaySettingsPage::fpsLimitChanged);

    m_vsyncCheck = new QCheckBox("VSync");
    m_vsyncCheck->setChecked(false);
    connect(m_vsyncCheck, &QCheckBox::toggled,
            this, &DisplaySettingsPage::vsyncChanged);

    m_framePacingCheck = new QCheckBox("Frame Pacing");
    m_framePacingCheck->setChecked(true);
    // connect if needed

    fpsLayout->addWidget(fpsLabel, 0, 0);
    fpsLayout->addWidget(m_fpsLimitSpin, 0, 1);
    fpsLayout->addWidget(m_vsyncCheck, 1, 0, 1, 2);
    fpsLayout->addWidget(m_framePacingCheck, 2, 0, 1, 2);

    mainLayout->addWidget(fpsGroup);

    // Display Mode
    auto *modeGroup = new QGroupBox("Display Mode");
    auto *modeLayout = new QHBoxLayout(modeGroup);
    modeLayout->setContentsMargins(16, 24, 16, 16);

    auto *modeLabel = new QLabel("Mode:");
    m_displayModeCombo = new QComboBox();
    m_displayModeCombo->addItems({"Fullscreen", "Borderless Fullscreen", "Windowed"});
    connect(m_displayModeCombo, QOverload<int>::of(&QComboBox::currentIndexChanged),
            [this](int index) {
                emit modeChanged(m_displayModeCombo->itemText(index));
            });

    modeLayout->addWidget(modeLabel);
    modeLayout->addWidget(m_displayModeCombo);
    modeLayout->addStretch();

    mainLayout->addWidget(modeGroup);

    // Display Scaling
    auto *scalingGroup = new QGroupBox("Display Scaling");
    auto *scalingLayout = new QHBoxLayout(scalingGroup);
    scalingLayout->setContentsMargins(16, 24, 16, 16);

    auto *scalingLabel = new QLabel("Scaling:");
    m_scalingSlider = new QSlider(Qt::Horizontal);
    m_scalingSlider->setRange(50, 200); // 0.5x to 2.0x
    m_scalingSlider->setValue(100);
    m_scalingSlider->setSingleStep(5);
    m_scalingSlider->setPageStep(25);
    m_scalingSlider->setTickInterval(25);
    m_scalingSlider->setTickPosition(QSlider::TicksBelow);
    
    m_scalingLabel = new QLabel("1.00x");
    m_scalingLabel->setMinimumWidth(50);
    m_scalingLabel->setAlignment(Qt::AlignRight | Qt::AlignVCenter);

    connect(m_scalingSlider, &QSlider::valueChanged, [this](int value) {
        double scaling = value / 100.0;
        m_scalingLabel->setText(QString("%1x").arg(scaling, 0, 'f', 2));
        emit scalingChanged(scaling);
    });

    scalingLayout->addWidget(scalingLabel);
    scalingLayout->addWidget(m_scalingSlider);
    scalingLayout->addWidget(m_scalingLabel);

    mainLayout->addWidget(scalingGroup);

    mainLayout->addStretch();
}

void DisplaySettingsPage::populateResolutionPresets() {
    struct Preset { QString name; int w, h; };
    QVector<Preset> presets = {
        {"720p (1280x720)", 1280, 720},
        {"900p (1600x900)", 1600, 900},
        {"1080p (1920x1080)", 1920, 1080},
        {"1440p (2560x1440)", 2560, 1440},
        {"Ultrawide (3440x1440)", 3440, 1440},
        {"4K (3840x2160)", 3840, 2160},
        {"Custom", 0, 0}
    };

    for (const auto &p : presets) {
        m_resolutionPresetCombo->addItem(p.name);
        m_resolutionPresetCombo->setItemData(m_resolutionPresetCombo->count() - 1, QVariant::fromValue(qMakePair(p.w, p.h)));
    }

    m_resolutionPresetCombo->setCurrentText("1080p (1920x1080)");
}