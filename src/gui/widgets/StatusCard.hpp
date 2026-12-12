// StatusCard.hpp
#ifndef STATUS_CARD_HPP
#define STATUS_CARD_HPP

#include <QWidget>
#include <QLabel>
#include <QProgressBar>

class StatusCard : public QWidget {
    Q_OBJECT

public:
    explicit StatusCard(const QString &title, const QString &value, const QString &unit = "", QWidget *parent = nullptr);
    
    void setValue(const QString &value);
    void setStatus(bool ok);
    
private:
    QLabel *m_titleLabel;
    QLabel *m_valueLabel;
    QLabel *m_unitLabel;
    QLabel *m_statusIndicator;
};

#endif // STATUS_CARD_HPP