// MetricChart.hpp
#ifndef METRIC_CHART_HPP
#define METRIC_CHART_HPP

#include <QChartView>
#include <QLineSeries>
#include <QValueAxis>
#include <QVector>
#include <QPointF>

class MetricChart : public QChartView {
    Q_OBJECT

public:
    explicit MetricChart(const QString &title, const QString &color, double minY = 0, double maxY = 100, QWidget *parent = nullptr);
    
    void addDataPoint(double value);
    void setRange(double minY, double maxY);
    void setMaxPoints(int maxPoints);

private:
    void setupChart();
    
    QLineSeries *m_series = nullptr;
    QValueAxis *m_axisX = nullptr;
    QValueAxis *m_axisY = nullptr;
    QVector<QPointF> m_data;
    int m_dataIndex = 0;
    int m_maxPoints = 120;
    double m_minY = 0;
    double m_maxY = 100;
    QString m_color;
};

#endif // METRIC_CHART_HPP