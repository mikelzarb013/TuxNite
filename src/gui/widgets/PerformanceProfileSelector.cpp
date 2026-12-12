// PerformanceProfileSelector.cpp
#include "PerformanceProfileSelector.hpp"
#include <QHBoxLayout>
#include <QLabel>
#include <QComboBox>

PerformanceProfileSelector::PerformanceProfileSelector(QWidget *parent)
    : QWidget(parent) {
    auto *layout = new QHBoxLayout(this);
    layout->setContentsMargins(0, 0, 0, 0);
    layout->setSpacing(8);

    auto *label = new QLabel("Profile:");
    label->setStyleSheet("font-weight: 500;");
    
    m_combo = new QComboBox();
    m_combo->addItems({"Maximum Performance", "Balanced", "Compatibility", "Custom"});
    m_combo->setCurrentText("Balanced");
    m_combo->setMinimumWidth(200);
    
    connect(m_combo, QOverload<int>::of(&QComboBox::currentIndexChanged),
            [this](int index) {
                emit profileChanged(m_combo->itemText(index));
            });

    layout->addWidget(label);
    layout->addWidget(m_combo);
    layout->addStretch();
}