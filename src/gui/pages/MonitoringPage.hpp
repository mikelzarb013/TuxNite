// MonitoringPage.hpp
#ifndef MONITORING_PAGE_HPP
#define MONITORING_PAGE_HPP

#include <QWidget>
#include <QVBoxLayout>
#include <QLabel>
#include <QProgressBar>
#include <QGroupBox>
#include <QGridLayout>
#include <QChartView>
#include <QLineSeries>
#include <QValueAxis>
#include <QDateTimeAxis>
#include <QTimer>

class MonitoringPage : public QWidget {
    Q_OBJECT

public:
    explicit MonitoringPage(QWidget *parent = nullptr);

public slots:
    void updateHealth(const QString &healthJson);
    void updateMetrics(const QJsonObject &metrics);

private:
    void setupUI();
    void setupCharts();
    void updateChartData();
    
    // Metrics display
    QLabel *m_fpsLabel = nullptr;
    QLabel *m_frameTimeLabel = nullptr;
    QLabel *m_cpuUsageLabel = nullptr;
    QLabel *m_gpuUsageLabel = nullptr;
    QLabel *m_ramUsageLabel = nullptr;
    QLabel *m_cpuTempLabel = nullptr;
    QLabel *m_gpuTempLabel = nullptr;
    
    // Charts
    QChartView *m_fpsChartView = nullptr;
    QChartView *m_cpuChartView = nullptr;
    QChartView *m_gpuChartView = nullptr;
    QChartView *m_ramChartView = nullptr;
    
    QLineSeries *m_fpsSeries = nullptr;
    QLineSeries *m_cpuSeries = nullptr;
    QLineSeries *m_gpuSeries = nullptr;
    QLineSeries *m_ramSeries = nullptr;
    
    QTimer *m_updateTimer = nullptr;
    
    // Data buffers
    QVector<QPointF> m_fpsData;
    QVector<QPointF> m_cpuData;
    QVector<QPointF> m_gpuData;
    QVector<QPointF> m_ramData;
    
    int m_dataIndex = 0;
    const int m_maxDataPoints = 120; // 60 seconds at 500ms interval
};

#endif // MONITORING_PAGE_HPP