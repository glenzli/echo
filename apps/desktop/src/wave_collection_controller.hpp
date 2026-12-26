//! Admission and progress for one user-confirmed batch of Wave exports.
#pragma once

#include <QFutureWatcher>
#include <QObject>
#include <QStringList>
#include <QTimer>
#include <QUrl>
#include <QVariantList>
#include <QVariantMap>

class WaveCollectionController final : public QObject {
    Q_OBJECT
    Q_PROPERTY(bool busy READ busy NOTIFY stateChanged)
    Q_PROPERTY(QString notice READ notice NOTIFY stateChanged)

  public:
    explicit WaveCollectionController(QString catalog, QObject* parent = nullptr);
    ~WaveCollectionController() override;
    bool busy() const {
        return busy_;
    }
    QString notice() const {
        return notice_;
    }

    Q_INVOKABLE void collect(
        const QList<QUrl>& files,
        bool memory,
        const QVariantList& sources = {},
        const QString& editingCopy = {}
    );
    Q_INVOKABLE QVariantList relatedSounds(const QString& id, int offset) const;
    Q_INVOKABLE bool removeRelation(const QVariantMap& relation);

  signals:
    void stateChanged();
    void libraryChanged();

  private:
    struct IntakeJob {
        QString id;
        QString name;
    };
    struct Admission {
        QList<IntakeJob> jobs;
        QStringList failures;
    };

    void checkJobs();
    void updateNotice();

    QString catalog_;
    QFutureWatcher<Admission> admission_;
    QTimer poll_;
    QList<IntakeJob> pending_;
    QStringList failures_;
    QString notice_;
    qsizetype collected_ = 0;
    bool busy_ = false;
};
