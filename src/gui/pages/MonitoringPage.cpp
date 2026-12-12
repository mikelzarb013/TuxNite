// MonitoringPage.cpp
#include "MonitoringPage.hpp"
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QGridLayout>
#include <QLabel>
#include <QProgressBar>
#include <QGroupBox>
#include <QChartView>
#include <QLineSeries>
#include <QValueAxis>
#include <QDateTimeAxis>
#include <QChart>
#include <QTimer>
#include <QJsonObject>
#include <QJsonDocument>
#include <QDebug>
#include <QRandomGenerator>

MonitoringPage::MonitoringPage(QWidget *parent)
    : QWidget(parent) {
    setupUI();
    setupCharts();
    
    // Update timer
    m_updateTimer = new QTimer(this);
    connect(m_updateTimer, &QTimer::timeout, this, &MonitoringPage::updateChartData);
    m_updateTimer->start(500); // 500ms update interval
}

void MonitoringPage::setupUI() {
    auto *mainLayout = new QVBoxLayout(this);
    mainLayout->setContentsMargins(24, 24, 24, 24);
    mainLayout->setSpacing(20);

    // Title
    auto *titleLabel = new QLabel("Performance Monitoring");
    titleLabel->setObjectName("titleLabel");
    mainLayout->addWidget(titleLabel);

    // Current metrics grid
    auto *metricsGroup = new QGroupBox("Live Metrics");
    auto *metricsLayout = new QGridLayout(metricsGroup);
    metricsLayout->setContentsMargins(16, 24, 16, 16);
    metricsLayout->setSpacing(16);

    // FPS
    auto *fpsLabel = new QLabel("FPS (Rendered):");
    fpsLabel->setStyleSheet("font-weight: 500;");
    m_fpsLabel = new QLabel("--");
    m_fpsLabel->setStyleSheet("font-size: 24px; font-weight: 600; color: #ff6b35; font-family: monospace;");
    metricsLayout->addWidget(fpsLabel, 0, 0);
    metricsLayout->addWidget(m_fpsLabel, 0, 1);

    // Frame Time
    auto *ftLabel = new QLabel("Frame Time (p50):");
    ftLabel->setStyleSheet("font-weight: 500;");
    m_frameTimeLabel = new QLabel("-- ms");
    m_frameTimeLabel->setStyleSheet("font-size: 18px; font-weight: 500; color: #eaeaea; font-family: monospace;");
    metricsLayout->addWidget(ftLabel, 0, 2);
    metricsLayout->addWidget(m_frameTimeLabel, 0, 3);

    // CPU Usage
    auto *cpuLabel = new QLabel("CPU Usage:");
    cpuLabel->setStyleSheet("font-weight: 500;");
    m_cpuUsageLabel = new QLabel("--%");
    m_cpuUsageLabel->setStyleSheet("font-size: 24px; font-weight: 600; color: #4ade80; font-family: monospace;");
    metricsLayout->addWidget(cpuLabel, 1, 0);
    metricsLayout->addWidget(m_cpuUsageLabel, 1, 1);

    // GPU Usage
    auto *gpuLabel = new QLabel("GPU Usage:");
    gpuLabel->setStyleSheet("font-weight: 500;");
    m_gpuUsageLabel = new QLabel("--%");
    m_gpuUsageLabel->setStyleSheet("font-size: 18px; font-weight: 500; color: #60a5fa; font-family: monospace;");
    metricsLayout->addWidget(gpuLabel, 1, 2);
    metricsLayout->addWidget(m_gpuUsageLabel, 1, 3);

    // RAM Usage
    auto *ramLabel = new QLabel("RAM Usage:");
    ramLabel->setStyleSheet("font-weight: 500;");
    m_ramUsageLabel = new QLabel("-- MB / -- MB");
    m_ramUsageLabel->setStyleSheet("font-size: 18px; font-weight: 500; color: #fbbf24; font-family: monospace;");
    metricsLayout->addWidget(ramLabel, 2, 0);
    metricsLayout->addWidget(m_ramUsageLabel, 2, 1);

    // CPU Temp
    auto *cpuTempLabel = new QLabel("CPU Temp:");
    cpuTempLabel->setStyleSheet("font-weight: 500;");
    m_cpuTempLabel = new QLabel("--°C");
    m_cpuTempLabel->setStyleSheet("font-size: 18px; font-weight: 500; color: #f87171; font-family: monospace;");
    metricsLayout->addWidget(cpuTempLabel, 2, 2);
    metricsLayout->addWidget(m_cpuTempLabel, 2, 3);

    // GPU Temp
    auto *gpuTempLabel = new QLabel("GPU Temp:");
    gpuTempLabel->setStyleSheet("font-weight: 500;");
    m_gpuTempLabel = new QLabel("--°C");
    m_gpuTempLabel->setStyleSheet("font-size: 18px; font-weight: 500; color: #f87171; font-family: monospace;");
    metricsLayout->addWidget(gpuTempLabel, 3, 0);
    metricsLayout->addWidget(m_gpuTempLabel, 3, 1);

    mainLayout->addWidget(metricsGroup);

    // Charts
    auto *chartsGroup = new QGroupBox("Performance History (Last 60s)");
    auto *chartsLayout = new QGridLayout(chartsGroup);
    chartsLayout->setContentsMargins(16, 24, 16, 16);
    chartsLayout->setSpacing(16);

    m_fpsChartView = new QChartView();
    m_fpsChartView->setRenderHint(QPainter::Antialiasing);
    m_fpsChartView->setMinimumHeight(200);
    
    m_cpuChartView = new QChartView();
    m_cpuChartView->setRenderHint(QPainter::Antialiasing);
    m_cpuChartView->setMinimumHeight(200);
    
    m_gpuChartView = new QChartView();
    m_gpuChartView->setRenderHint(QPainter::Antialiasing);
    m_gpuChartView->setMinimumHeight(200);
    
    m_ramChartView = new QChartView();
    m_ramChartView->setRenderHint(QPainter::Antialiasing);
    m_ramChartView->setMinimumHeight(200);

    chartsLayout->addWidget(m_fpsChartView, 0, 0);
    chartsLayout->addWidget(m_cpuChartView, 0, 1);
    chartsLayout->addWidget(m_gpuChartView, 1, 0);
    chartsLayout->addWidget(m_ramChartView, 1, 1);

    mainLayout->addWidget(chartsGroup);

    mainLayout->addStretch();
}

void MonitoringPage::setupCharts() {
    // FPS Chart
    auto *fpsChart = new QChart();
    fpsChart->setTitle("FPS (Rendered)");
    fpsChart->setTitleBrush(QBrush(QColor("#eaeaea")));
    fpsChart->setBackgroundBrush(QBrush(QColor("#16213e")));
    fpsChart->legend()->hide();
    
    m_fpsSeries = new QLineSeries();
    m_fpsSeries->setColor(QColor("#ff6b35"));
    m_fpsSeries->setPen(QPen(QColor("#ff6b35"), 2));
    fpsChart->addSeries(m_fpsSeries);
    
    auto *fpsAxisX = new QValueAxis();
    fpsAxisX->setRange(0, m_maxDataPoints);
    fpsAxisX->setLabelsVisible(false);
    fpsAxisX->setGridLineColor(QColor("#1f4068"));
    fpsChart->addAxis(fpsAxisX, Qt::AlignBottom);
    m_fpsSeries->attachAxis(fpsAxisX);
    
    auto *fpsAxisY = new QValueAxis();
    fpsAxisY->setRange(0, 200);
    fpsAxisY->setLabelFormat("%.0f");
    fpsAxisY->setGridLineColor(QColor("#1f4068"));
    fpsAxisY->setLabelsColor(QColor("#888"));
    fpsChart->addAxis(fpsAxisY, Qt::AlignLeft);
    m_fpsSeries->attachAxis(fpsAxisY);
    
    m_fpsChartView->setChart(fpsChart);

    // CPU Chart
    auto *cpuChart = new QChart();
    cpuChart->setTitle("CPU Usage (%)");
    cpuChart->setTitleBrush(QBrush(QColor("#eaeaea")));
    cpuChart->setBackgroundBrush(QBrush(QColor("#16213e")));
    cpuChart->legend()->hide();
    
    m_cpuSeries = new QLineSeries();
    m_cpuSeries->setColor(QColor("#4ade80"));
    m_cpuSeries->setPen(QPen(QColor("#4ade80"), 2));
    cpuChart->addSeries(m_cpuSeries);
    
    auto *cpuAxisX = new QValueAxis();
    cpuAxisX->setRange(0, m_maxDataPoints);
    cpuAxisX->setLabelsVisible(false);
    cpuAxisX->setGridLineColor(QColor("#1f4068"));
    cpuChart->addAxis(cpuAxisX, Qt::AlignBottom);
    m_cpuSeries->attachAxis(cpuAxisX);
    
    auto *cpuAxisY = new QValueAxis();
    cpuAxisY->setRange(0, 100);
    cpuAxisY->setLabelFormat("%.0f%%");
    cpuAxisY->setGridLineColor(QColor("#1f4068"));
    cpuAxisY->setLabelsColor(QColor("#888"));
    cpuChart->addAxis(cpuAxisY, Qt::AlignLeft);
    m_cpuSeries->attachAxis(cpuAxisY);
    
    m_cpuChartView->setChart(cpuChart);

    // GPU Chart
    auto *gpuChart = new QChart();
    gpuChart->setTitle("GPU Usage (%)");
    gpuChart->setTitleBrush(QBrush(QColor("#eaeaea")));
    gpuChart->setBackgroundBrush(QBrush(QColor("#16213e")));
    gpuChart->legend()->hide();
    
    m_gpuSeries = new QLineSeries();
    m_gpuSeries->setColor(QColor("#60a5fa"));
    m_gpuSeries->setPen(QPen(QColor("#60a5fa"), 2));
    gpuChart->addSeries(m_gpuSeries);
    
    auto *gpuAxisX = new QValueAxis();
    gpuAxisX->setRange(0, m_maxDataPoints);
    gpuAxisX->setLabelsVisible(false);
    gpuAxisX->setGridLineColor(QColor("#1f4068"));
    gpuChart->addAxis(gpuAxisX, Qt::AlignBottom);
    m_gpuSeries->attachAxis(gpuAxisX);
    
    auto *gpuAxisY = new QValueAxis();
    gpuAxisY->setRange(0, 100);
    gpuAxisY->setLabelFormat("%.0f%%");
    gpuAxisY->setGridLineColor(QColor("#1f4068"));
    gpuAxisY->setLabelsColor(QColor("#888"));
    gpuChart->addAxis(gpuAxisY, Qt::AlignLeft);
    m_gpuSeries->attachAxis(gpuAxisY);
    
    m_gpuChartView->setChart(gpuChart);

    // RAM Chart
    auto *ramChart = new QChart();
    ramChart->setTitle("RAM Usage (MB)");
    ramChart->setTitleBrush(QBrush(QColor("#eaeaea")));
    ramChart->setBackgroundBrush(QBrush(QColor("#16213e")));
    ramChart->legend()->hide();
    
    m_ramSeries = new QLineSeries();
    m_ramSeries->setColor(QColor("#fbbf24"));
    m_ramSeries->setPen(QPen(QColor("#fbbf24"), 2));
    ramChart->addSeries(m_ramSeries);
    
    auto *ramAxisX = new QValueAxis();
    ramAxisX->setRange(0, m_maxDataPoints);
    ramAxisX->setLabelsVisible(false);
    ramAxisX->setGridLineColor(QColor("#1f4068"));
    ramChart->addAxis(ramAxisX, Qt::AlignBottom);
    m_ramSeries->attachAxis(ramAxisX);
    
    auto *ramAxisY = new QValueAxis();
    ramAxisY->setRange(0, 16384); // 16 GB max
    ramAxisY->setLabelFormat("%.0f MB");
    ramAxisY->setGridLineColor(QColor("#1f4068"));
    ramAxisY->setLabelsColor(QColor("#888"));
    ramChart->addAxis(ramAxisY, Qt::AlignLeft);
    m_ramSeries->attachAxis(ramAxisY);
    
    m_ramChartView->setChart(ramChart);
}

void MonitoringPage::updateHealth(const QString &healthJson) {
    // Update health indicators if needed
    QJsonDocument doc = QJsonDocument::fromJson(healthJson.toUtf8());
    if (!doc.isObject()) return;
}

void MonitoringPage::updateMetrics(const QJsonObject &metrics) {
    // Update live metrics display
    if (metrics.contains("fps")) {
        double fps = metrics["fps"].toDouble();
        m_fpsLabel->setText(QString::number(fps, 'f', 1));
    }
    
    if (metrics.contains("frame_time_ms")) {
        double ft = metrics["frame_time_ms"].toDouble();
        m_frameTimeLabel->setText(QString::number(ft, 'f', 1) + " ms");
    }
    
    if (metrics.contains("cpu_usage")) {
        double cpu = metrics["cpu_usage"].toDouble();
        m_cpuUsageLabel->setText(QString::number(cpu, 'f', 1) + "%");
    }
    
    if (metrics.contains("gpu_usage")) {
        double gpu = metrics["gpu_usage"].toDouble();
        m_gpuUsageLabel->setText(QString::number(gpu, 'f', 1) + "%");
    }
    
    if (metrics.contains("ram_used_mb") && metrics.contains("ram_total_mb")) {
        int used = metrics["ram_used_mb"].toInt();
        int total = metrics["ram_total_mb"].toInt();
        m_ramUsageLabel->setText(QString("%1 MB / %2 MB").arg(used).arg(total));
    }
    
    if (metrics.contains("cpu_temp")) {
        double temp = metrics["cpu_temp"].toDouble();
        if (temp > 0) {
            m_cpuTempLabel->setText(QString::number(temp, 'f', 1) + "°C");
        } else {
            m_cpuTempLabel->setText("N/A");
        }
    }
    
    if (metrics.contains("gpu_temp")) {
        double temp = metrics["gpu_temp"].toDouble();
        if (temp > 0) {
            m_gpuTempLabel->setText(QString::number(temp, 'f', 1) + "°C");
        } else {
            m_gpuTempLabel->setText("N/A");
        }
    }
}

void MonitoringPage::updateChartData() {
    // In real implementation, this would fetch from D-Bus
    // For now, generate some demo data
    m_dataIndex++;
    
    // FPS data (simulate 60 FPS with some variation)
    double fps = 60.0 + qSin(m_dataIndex * 0.1) * 5.0 + (QRandomGenerator::global()->bounded(10) - 5) * 0.5;
    m_fpsData.append(QPointF(m_dataIndex, fps));
    
    // CPU data
    double cpu = 40.0 + qSin(m_dataIndex * 0.05) * 15.0 + (QRandomGenerator::global()->bounded(20) - 10) * 0.5;
    m_cpuData.append(QPointF(m_dataIndex, qBound(0.0, cpu, 100.0)));
    
    // GPU data
    double gpu = 60.0 + qSin(m_dataIndex * 0.07) * 20.0 + (QRandomGenerator::global()->bounded(10) - 5) * 0.5;
    m_gpuData.append(QPointF(m_dataIndex, qBound(0.0, gpu, 100.0)));
    
    // RAM data
    double ram = 4096.0 + qSin(m_dataIndex * 0.03) * 512.0;
    m_ramData.append(QPointF(m_dataIndex, ram));
    
    // Trim old data
    while (m_fpsData.size() > m_maxDataPoints) {
        m_fpsData.removeFirst();
        m_cpuData.removeFirst();
        m_gpuData.removeFirst();
        m_ramData.removeFirst();
    }
    
    // Update series
    m_fpsSeries->replace(m_fpsData);
    m_cpuSeries->replace(m_cpuData);
    m_gpuSeries->replace(m_gpuData);
    m_ramSeries->replace(m_ramData);
    
    // Scroll X axis
    int minX = m_dataIndex - m_maxDataPoints;
    int maxX = m_dataIndex;
    
    if (m_fpsChartView->chart()) {
        m_fpsChartView->chart()->axes(Qt::Horizontal).first()->setRange(minX, maxX);
    }
    if (m_cpuChartView->chart()) {
        m_cpuChartView->chart()->axes(Qt::Horizontal).first()->setRange(minX, maxX);
    }
    if (m_gpuChartView->chart()) {
        m_gpuChartView->chart()->axes(Qt::Horizontal).first()->setRange(minX, maxX);
    }
    if (m_ramChartView->chart()) {
        m_ramChartView->chart()->axes(Qt::Horizontal).first()->setRange(minX, maxX);
    }
}