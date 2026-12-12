// StatusCard.cpp
#include "StatusCard.hpp"
#include <QHBoxLayout>
#include <QLabel>

StatusCard::StatusCard(const QString &title, const QString &value, const QString &unit, QWidget *parent)
    : QWidget(parent) {
    auto *layout = new QHBoxLayout(this);
    layout->setContentsMargins(12, 8, 12, 8);
    layout->setSpacing(8);

    m_titleLabel = new QLabel(title);
    m_titleLabel->setStyleSheet("font-size: 13px; color: #888;");
    
    m_valueLabel = new QLabel(value);
    m_valueLabel->setStyleSheet("font-size: 20px; font-weight: 600; color: #eaeaea; font-family: monospace;");
    
    m_unitLabel = new QLabel(unit);
    m_unitLabel->setStyleSheet("font-size: 13px; color: #888;");
    
    m_statusIndicator = new QLabel("●");
    m_statusIndicator->setStyleSheet("font-size: 12px; color: #4ade80;");
    m_statusIndicator->setFixedWidth(16);

    layout->addWidget(m_titleLabel);
    layout->addStretch();
    layout->addWidget(m_valueLabel);
    layout->addWidget(m_unitLabel);
    layout->addWidget(m_statusIndicator);
}

void StatusCard::setValue(const QString &value) {
    m_valueLabel->setText(value);
}

void StatusCard::setStatus(bool ok) {
    m_statusIndicator->setStyleSheet(QString("font-size: 12px; color: %1;").arg(ok ? "#4ade80" : "#f87171"));
}