// PerformanceProfileSelector.hpp
#ifndef PERFORMANCE_PROFILE_SELECTOR_HPP
#define PERFORMANCE_PROFILE_SELECTOR_HPP

#include <QWidget>
#include <QComboBox>
#include <QLabel>

class PerformanceProfileSelector : public QWidget {
    Q_OBJECT

public:
    explicit PerformanceProfileSelector(QWidget *parent = nullptr);

signals:
    void profileChanged(const QString &profile);

private:
    QComboBox *m_combo = nullptr;
};

#endif // PERFORMANCE_PROFILE_SELECTOR_HPP