//! Native library-to-editor handoff and explicit intake owner.
#pragma once

#include <QFutureWatcher>
#include <QObject>
#include <QString>
#include <QStringList>
#include <QUrl>
#include <QVariantList>
#include <QVariantMap>

class WaveLibraryController final : public QObject {
    Q_OBJECT
    Q_PROPERTY(bool busy READ busy NOTIFY stateChanged)
    Q_PROPERTY(QString notice READ notice NOTIFY stateChanged)
  public:
    WaveLibraryController(QString catalog, QString cache, QObject* parent = nullptr);
    ~WaveLibraryController() override;
    bool busy() const {
        return watcher_.isRunning();
    }
    QString notice() const {
        return notice_;
    }
    Q_INVOKABLE void openEditor();
    Q_INVOKABLE void
    openSelection(const QVariantList& assets, const QString& layout = {}, const QString& name = {});
    Q_INVOKABLE void openAssembly(const QString& id, qint64 revision);
    Q_INVOKABLE void openProject(const QUrl& path);
    Q_INVOKABLE void collect(const QList<QUrl>& files, bool memory);
  signals:
    void stateChanged();

  private:
    struct Reply {
        QString path;
        QString error;
    };
    void exportSelection(const QVariantMap& request);
    void start(const QStringList& arguments);
    void updateNotice(const QString& text);
    bool available();
    QString catalog_, cache_, binary_, notice_;
    QFutureWatcher<Reply> watcher_;
};
