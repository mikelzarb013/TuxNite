// PerformanceSettingsPage.cpp
#include "PerformanceSettingsPage.hpp"
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QGridLayout>
#include <QLabel>
#include <QComboBox>
#include <QSpinBox>
#include <QLineEdit>
#include <QGroupBox>
#include <QCheckBox>
#include <QDebug>

PerformanceSettingsPage::PerformanceSettingsPage(QWidget *parent)
    : QWidget(parent) {
    setupUI();
}

void PerformanceSettingsPage::setupUI() {
    auto *mainLayout = new QVBoxLayout(this);
    mainLayout->setContentsMargins(24, 24, 24, 24);
    mainLayout->setSpacing(20);

    // Title
    auto *titleLabel = new QLabel("Performance Settings");
    titleLabel->setObjectName("titleLabel");
    mainLayout->addWidget(titleLabel);

    // Performance Profile Preset
    auto *profileGroup = new QGroupBox("Performance Profile");
    auto *profileLayout = new QHBoxLayout(profileGroup);
    profileLayout->setContentsMargins(16, 24, 16, 16);

    auto *profileLabel = new QLabel("Preset:");
    m_profileCombo = new QComboBox();
    m_profileCombo->addItems({"Maximum Performance", "Balanced", "Compatibility", "Custom"});
    connect(m_profileCombo, QOverload<int>::of(&QComboBox::currentIndexChanged),
            [this](int index) {
                QString preset = m_profileCombo->itemText(index);
                emit profileChanged(preset);
                setupPreset(preset);
            });

    profileLayout->addWidget(profileLabel);
    profileLayout->addWidget(m_profileCombo);
    profileLayout->addStretch();

    mainLayout->addWidget(profileGroup);

    // CPU Configuration
    auto *cpuGroup = new QGroupBox("CPU Configuration");
    auto *cpuLayout = new QGridLayout(cpuGroup);
    cpuLayout->setContentsMargins(16, 24, 16, 16);
    cpuLayout->setSpacing(12);

    auto *coresLabel = new QLabel("CPU Cores (0 = Auto):");
    m_cpuCoresSpin = new QSpinBox();
    m_cpuCoresSpin->setRange(0, 64);
    m_cpuCoresSpin->setValue(0);
    m_cpuCoresSpin->setSpecialValueText("Auto (All - 1)");
    connect(m_cpuCoresSpin, QOverload<int>::of(&QSpinBox::valueChanged),
            this, &PerformanceSettingsPage::cpuCoresChanged);

    auto *governorLabel = new QLabel("CPU Governor:");
    m_cpuGovernorCombo = new QComboBox();
    m_cpuGovernorCombo->addItems({"performance", "powersave", "schedutil", "ondemand", "conservative", "auto"});
    m_cpuGovernorCombo->setCurrentText("auto");
    connect(m_cpuGovernorCombo, QOverload<int>::of(&QComboBox::currentIndexChanged),
            [this](int index) {
                emit cpuGovernorChanged(m_cpuGovernorCombo->itemText(index));
            });

    auto *eppLabel = new QLabel("Energy Performance Preference:");
    m_cpuEppCombo = new QComboBox();
    m_cpuEppCombo->addItems({"performance", "balance_performance", "balance_power", "power", "auto"});
    m_cpuEppCombo->setCurrentText("auto");
    connect(m_cpuEppCombo, QOverload<int>::of(&QComboBox::currentIndexChanged),
            [this](int index) {
                emit cpuEppChanged(m_cpuEppCombo->itemText(index));
            });

    auto *affinityLabel = new QLabel("CPU Affinity (comma-separated, empty = all):");
    m_cpuAffinityEdit = new QLineEdit();
    m_cpuAffinityEdit->setPlaceholderText("e.g., 0,2,4,6");
    // connect if needed

    cpuLayout->addWidget(coresLabel, 0, 0);
    cpuLayout->addWidget(m_cpuCoresSpin, 0, 1);
    cpuLayout->addWidget(governorLabel, 1, 0);
    cpuLayout->addWidget(m_cpuGovernorCombo, 1, 1);
    cpuLayout->addWidget(eppLabel, 2, 0);
    cpuLayout->addWidget(m_cpuEppCombo, 2, 1);
    cpuLayout->addWidget(affinityLabel, 3, 0);
    cpuLayout->addWidget(m_cpuAffinityEdit, 3, 1);

    mainLayout->addWidget(cpuGroup);

    // RAM Configuration
    auto *ramGroup = new QGroupBox("Memory Configuration");
    auto *ramLayout = new QHBoxLayout(ramGroup);
    ramLayout->setContentsMargins(16, 24, 16, 16);

    auto *ramLabel = new QLabel("RAM Limit (MB, 0 = Auto):");
    m_ramSpin = new QSpinBox();
    m_ramSpin->setRange(0, 131072); // 128 GB max
    m_ramSpin->setValue(0);
    m_ramSpin->setSpecialValueText("Auto (80% System RAM)");
    m_ramSpin->setSingleStep(512);
    connect(m_ramSpin, QOverload<int>::of(&QSpinBox::valueChanged),
            this, &PerformanceSettingsPage::ramChanged);

    ramLayout->addWidget(ramLabel);
    ramLayout->addWidget(m_ramSpin);
    ramLayout->addStretch();

    mainLayout->addWidget(ramGroup);

    // GPU Backend
    auto *gpuGroup = new QGroupBox("Graphics Backend");
    auto *gpuLayout = new QHBoxLayout(gpuGroup);
    gpuLayout->setContentsMargins(16, 24, 16, 16);

    auto *gpuLabel = new QLabel("Backend:");
    m_gpuBackendCombo = new QComboBox();
    m_gpuBackendCombo->addItems({"Auto", "Venus (Vulkan)", "VirGL (OpenGL)", "ANGLE (NVIDIA)", "SwiftShader (Software)"});
    connect(m_gpuBackendCombo, QOverload<int>::of(&QComboBox::currentIndexChanged),
            [this](int index) {
                emit gpuBackendChanged(m_gpuBackendCombo->itemText(index));
            });

    gpuLayout->addWidget(gpuLabel);
    gpuLayout->addWidget(m_gpuBackendCombo);
    gpuLayout->addStretch();

    mainLayout->addWidget(gpuGroup);

    // ARM Translation Backend
    auto *transGroup = new QGroupBox("ARM Translation Backend");
    auto *transLayout = new QHBoxLayout(transGroup);
    transLayout->setContentsMargins(16, 24, 16, 16);

    auto *transLabel = new QLabel("Backend:");
    m_translationBackendCombo = new QComboBox();
    m_translationBackendCombo->addItems({"Auto", "libndk (Recommended)", "libhoudini (Intel)", "None"});
    connect(m_translationBackendCombo, QOverload<int>::of(&QComboBox::currentIndexChanged),
            [this](int index) {
                emit translationBackendChanged(m_translationBackendCombo->itemText(index));
            });

    transLayout->addWidget(transLabel);
    transLayout->addWidget(m_translationBackendCombo);
    transLayout->addStretch();

    mainLayout->addWidget(transGroup);

    // Background Apps
    auto *bgGroup = new QGroupBox("Background App Management");
    auto *bgLayout = new QHBoxLayout(bgGroup);
    bgLayout->setContentsMargins(16, 24, 16, 16);

    auto *bgLabel = new QLabel("Limit:");
    m_backgroundAppsCombo = new QComboBox();
    m_backgroundAppsCombo->addItems({"Minimal (Gaming)", "Balanced", "Normal (Default)"});
    connect(m_backgroundAppsCombo, QOverload<int>::of(&QComboBox::currentIndexChanged),
            [this](int index) {
                emit backgroundAppsLimitChanged(m_backgroundAppsCombo->itemText(index));
            });

    bgLayout->addWidget(bgLabel);
    bgLayout->addWidget(m_backgroundAppsCombo);
    bgLayout->addStretch();

    mainLayout->addWidget(bgGroup);

    mainLayout->addStretch();
}

void PerformanceSettingsPage::setupPreset(const QString &preset) {
    if (preset == "Maximum Performance") {
        m_cpuCoresSpin->setValue(0);
        m_cpuGovernorCombo->setCurrentText("performance");
        m_cpuEppCombo->setCurrentText("performance");
        m_ramSpin->setValue(0);
        m_gpuBackendCombo->setCurrentText("Auto");
        m_translationBackendCombo->setCurrentText("Auto");
        m_backgroundAppsCombo->setCurrentText("Minimal (Gaming)");
    } else if (preset == "Balanced") {
        m_cpuCoresSpin->setValue(0);
        m_cpuGovernorCombo->setCurrentText("powersave");
        m_cpuEppCombo->setCurrentText("balance_performance");
        m_ramSpin->setValue(0);
        m_gpuBackendCombo->setCurrentText("Auto");
        m_translationBackendCombo->setCurrentText("Auto");
        m_backgroundAppsCombo->setCurrentText("Balanced");
    } else if (preset == "Compatibility") {
        m_cpuCoresSpin->setValue(4);
        m_cpuGovernorCombo->setCurrentText("schedutil");
        m_cpuEppCombo->setCurrentText("balance_power");
        m_ramSpin->setValue(4096);
        m_gpuBackendCombo->setCurrentText("VirGL (OpenGL)");
        m_translationBackendCombo->setCurrentText("libhoudini (Intel)");
        m_backgroundAppsCombo->setCurrentText("Normal (Default)");
    }
    // Custom - don't change values
}