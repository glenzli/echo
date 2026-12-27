//! Latest-only desktop lifecycle for local search assistance.
#pragma once

#include <QObject>
#include <QStringList>
#include <QTimer>
#include <QVariantList>

#include <memory>

class LibrarySearchAssistantController : public QObject {
    Q_OBJECT
    Q_PROPERTY(QString query READ query NOTIFY changed)
    Q_PROPERTY(QString status READ status NOTIFY changed)
    Q_PROPERTY(int round READ round NOTIFY changed)
    Q_PROPERTY(QVariantList activity READ activity NOTIFY changed)
    Q_PROPERTY(QVariantList hits READ hits NOTIFY resultsChanged)

  public:
    LibrarySearchAssistantController(
        QString catalog,
        QString endpoint,
        bool enabled,
        QObject* parent = nullptr
    );
    ~LibrarySearchAssistantController() override;

    Q_INVOKABLE void consider(
        const QString& query,
        const QStringList& scope,
        const QStringList& seeds,
        int revision,
        bool strong
    );
    Q_INVOKABLE void stop();
    Q_INVOKABLE void retry();
    void setEnabled(bool enabled);
    void setRuntimeEndpoint(const QString& endpoint);

    [[nodiscard]] QString query() const {
        return request_.query;
    }
    [[nodiscard]] QString status() const {
        return status_;
    }
    [[nodiscard]] int round() const {
        return round_;
    }
    [[nodiscard]] QVariantList activity() const {
        return activity_;
    }
    [[nodiscard]] QVariantList hits() const {
        return hits_;
    }

  signals:
    void changed();
    void resultsChanged();

  private:
    struct Request {
        QString query;
        QStringList scope;
        QStringList seeds;
        int revision = 0;
        bool strong = false;
    };
    struct Active;

    void reset(const QString& status);
    void start();
    void refreshProgress();

    QString catalog_;
    QString endpoint_;
    bool enabled_;
    Request request_;
    QString status_;
    int round_ = 0;
    QVariantList activity_;
    QVariantList hits_;
    QTimer debounce_;
    QTimer poll_;
    quint64 generation_ = 0;
    std::shared_ptr<Active> active_;
};
