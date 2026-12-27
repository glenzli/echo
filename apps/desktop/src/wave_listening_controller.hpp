//! Runs Wave's native renderer off the GUI thread and publishes a pinned edition.
#pragma once

#include <QFutureWatcher>
#include <QObject>
#include <QString>
#include <QUrl>
#include <QVariantList>
#include <atomic>

class WaveApplication;

class WaveListeningController final : public QObject {
    Q_OBJECT
    Q_PROPERTY(bool busy READ busy NOTIFY stateChanged)
    Q_PROPERTY(QString notice READ notice NOTIFY stateChanged)

  public:
    WaveListeningController(QString catalog, WaveApplication& wave, QObject* parent = nullptr);
    ~WaveListeningController() override;
    bool busy() const {
        return busy_;
    }
    QString notice() const {
        return notice_;
    }
    Q_INVOKABLE void render(
        const QUrl& project,
        bool memory,
        bool keepProject,
        const QVariantList& sources,
        const QString& editingCopy,
        const QString& currentProject = {}
    );
    Q_INVOKABLE QVariantList projects() const;
    Q_INVOKABLE void update(const QString& id, bool finishAsAudio = false);
    Q_INVOKABLE QVariantList history(const QString& id, int offset = 0) const;
    Q_INVOKABLE void select(const QString& id, const QString& edition);

  signals:
    void stateChanged();
    void libraryChanged();

  private:
    WaveApplication& wave_;
    QString catalog_, notice_;
    bool busy_ = false;
    std::atomic_bool stopping_{false};
    QFutureWatcher<QString> watcher_;
};
