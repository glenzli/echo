//! Native library-to-editor handoff owner.
#pragma once

#include <QFutureWatcher>
#include <QObject>
#include <QString>
#include <QStringList>
#include <QUrl>
#include <QVariantList>
#include <QVariantMap>
#include <functional>
#include <optional>

class WaveLibraryController final : public QObject {
    Q_OBJECT
    Q_PROPERTY(bool busy READ busy NOTIFY stateChanged)
    Q_PROPERTY(QString notice READ notice NOTIFY stateChanged)
  public:
    WaveLibraryController(QString catalog, QString cache, QObject* parent = nullptr);
    ~WaveLibraryController() override;
    bool busy() const {
        return busy_;
    }
    QString notice() const {
        return notice_;
    }
    Q_INVOKABLE void openEditor();
    Q_INVOKABLE void
    openSelection(const QVariantList& assets, const QString& layout = {}, const QString& name = {});
    Q_INVOKABLE void openAssembly(const QString& id, qint64 revision);
    Q_INVOKABLE void openProject(const QUrl& path);
    Q_INVOKABLE void openProjectPath(const QString& path) {
        openProject(QUrl::fromLocalFile(path));
    }
    Q_INVOKABLE QVariantList recentEditingCopies(int offset = 0) const;
    Q_INVOKABLE void reopenEditingCopy(const QString& id);
    static QString listeningRenderer();
    static std::optional<int> dispatchEditorCommand(const QStringList& arguments);
  signals:
    void stateChanged();

  private:
    struct Reply {
        QString binary;
        QStringList arguments;
        QString error;
    };
    void exportSelection(const QVariantMap& request);
    void launch(QStringList arguments, std::function<QString()> prepareProject = {});
    void updateNotice(const QString& text);
    QString catalog_, cache_, notice_;
    QFutureWatcher<Reply> watcher_;
    bool busy_ = false;
};
