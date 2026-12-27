//! Local index lookup, background search fields, excerpts and explicit cloud expansion.
#pragma once

#include <QObject>
#include <QStringList>
#include <QTimer>
#include <QVariantList>

class LibraryLookupController : public QObject {
    Q_OBJECT
    Q_PROPERTY(QVariantList matches READ matches NOTIFY matchesChanged)
    Q_PROPERTY(QString resultsQuery READ resultsQuery NOTIFY matchesChanged)
    Q_PROPERTY(bool matchesCurrent READ matchesCurrent NOTIFY stateChanged)
    Q_PROPERTY(bool running READ running NOTIFY stateChanged)
    Q_PROPERTY(bool failed READ failed NOTIFY stateChanged)
    Q_PROPERTY(QVariantList passages READ passages NOTIFY passagesChanged)
    Q_PROPERTY(bool cloudRunning READ cloudRunning NOTIFY cloudChanged)
    Q_PROPERTY(QString cloudStatus READ cloudStatus NOTIFY cloudChanged)

  public:
    explicit LibraryLookupController(
        QString catalogPath,
        QString runtimeEndpoint,
        QObject* parent = nullptr
    );

    Q_INVOKABLE void
    lookup(const QString& query, const QStringList& eligibleIds, int revision, bool wholeMemory);
    Q_INVOKABLE void prepareRecords(int revision);
    Q_INVOKABLE void lookupPassages(const QString& assetId, const QString& query, int revision);
    Q_INVOKABLE void expand(const QString& query);
    void setRuntimeEndpoint(const QString& endpoint);

    [[nodiscard]] QVariantList matches() const {
        return matches_;
    }
    [[nodiscard]] QString resultsQuery() const {
        return results_query_;
    }
    [[nodiscard]] bool matchesCurrent() const {
        return results_generation_ == search_generation_;
    }
    [[nodiscard]] bool running() const {
        return running_;
    }
    [[nodiscard]] bool failed() const {
        return failed_;
    }
    [[nodiscard]] QVariantList passages() const {
        return passages_;
    }
    [[nodiscard]] bool cloudRunning() const {
        return cloud_working_;
    }
    [[nodiscard]] QString cloudStatus() const {
        return cloud_status_;
    }

  signals:
    void matchesChanged();
    void stateChanged();
    void recordsReady(int revision, const QString& recordsJson);
    void passagesChanged();
    void cloudChanged();

  private:
    void scheduleLookup();
    void startLookup();
    void startRecords();
    void startPassages();
    void resetExpansion();

    QString catalog_path_;
    QString runtime_endpoint_;
    QString query_;
    QStringList ids_;
    int revision_ = -1;
    bool whole_memory_ = false;
    QStringList expansions_;
    QTimer debounce_;
    quint64 search_generation_ = 0;
    quint64 search_started_ = 0;
    quint64 results_generation_ = 0;
    bool search_working_ = false;
    bool running_ = false;
    bool failed_ = false;
    QString results_query_;
    QVariantList matches_;

    int records_requested_ = -1;
    int records_started_ = -1;
    bool records_working_ = false;

    QString passage_asset_;
    QString passage_query_;
    int passage_revision_ = -1;
    quint64 passage_generation_ = 0;
    quint64 passage_started_ = 0;
    bool passage_working_ = false;
    QVariantList passages_;

    quint64 cloud_generation_ = 0;
    bool cloud_working_ = false;
    QString cloud_status_;
};
