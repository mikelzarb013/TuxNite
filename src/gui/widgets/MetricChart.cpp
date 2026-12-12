// MetricChart.cpp
#include "MetricChart.hpp"
#include <QChart>
#include <QPen>
#include <QBrush>
#include <QColor>
#include <QPainter>

MetricChart::MetricChart(const QString &title, const QString &color, double minY, double maxY, QWidget *parent)
    : QChartView(parent), m_minY(minY), m_maxY(maxY), m_color(color) {
    setupChart();
    chart()->setTitle(title);
    setRenderHint(QPainter::Antialiasing);
    setMinimumHeight(150);
}

void MetricChart::setupChart() {
    auto *chart = new QChart();
    chart->setTitle("");
    chart->setBackgroundBrush(QBrush(QColor("#16213e")));
    chart->legend()->hide();
    chart->setMargins(QMargins(0, 0, 0, 0));
    
    m_series = new QLineSeries();
    m_series->setColor(QColor(m_color));
    m_series->setPen(QPen(QColor(m_color), 2));
    chart->addSeries(m_series);
    
    m_axisX = new QValueAxis();
    m_axisX->setRange(0, m_maxPoints);
    m_axisX->setLabelsVisible(false);
    m_axisX->setGridLineColor(QColor("#1f4068"));
    m_axisX->setMinorGridLineColor(QColor("#1a1a2e"));
    chart->addAxis(m_axisX, Qt::AlignBottom);
    m_series->attachAxis(m_axisX);
    
    m_axisY = new QValueAxis();
    m_axisY->setRange(m_minY, m_maxY);
    m_axisY->setLabelFormat("%.0f");
    m_axisY->setGridLineColor(QColor("#1f4068"));
    m_axisY->setMinorGridLineColor(QColor("#1a1a2e"));
    m_axisY->setLabelsColor(QColor("#888"));
    chart->addAxis(m_axisY, Qt::AlignLeft);
    m_series->attachAxis(m_axisY);
    
    setChart(chart);
}

void MetricChart::addDataPoint(double value) {
    m_dataIndex++;
    m_data.append(QPointF(m_dataIndex, qBound(m_minY, value, m_maxY)));
    
    while (m_data.size() > m_maxPoints) {
        m_data.removeFirst();
    }
    
    m_series->replace(m_data);
    
    int minX = m_dataIndex - m_maxPoints;
    int maxX = m_dataIndex;
    if (minX < 0) minX = 0;
    m_axisX->setRange(minX, maxX);
}

void MetricChart::setRange(double minY, double maxY) {
    m_minY = minY;
    m_maxY = maxY;
    if (m_axisY) {
        m_axisY->setRange(minY, maxY);
    }
}

void MetricChart::setMaxPoints(int maxPoints) {
    m_maxPoints = maxPoints;
    if (m_axisX) {
        int minX = m_dataIndex - m_maxPoints;
        int maxX = m_dataIndex;
        if (minX < 0) minX = 0;
        m_axisX->setRange(minX, maxX);
    }
}