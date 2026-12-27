//! Shared discovery and preference for the local Wave application.
#pragma once

#include <QFutureWatcher>
#include <QObject>
#include <QStringList>
#include <QUrl>

class WaveApplication final : public QObject {
    Q_OBJECT
    Q_PROPERTY(QString configuredPath READ configuredPath NOTIFY changed)
    Q_PROPERTY(QString editorPath READ editorPath NOTIFY changed)
    Q_PROPERTY(QString rendererPath READ rendererPath NOTIFY changed)
    Q_PROPERTY(QString environmentPath READ environmentPath CONSTANT)
    Q_PROPERTY(QString errorText READ errorText NOTIFY changed)
    Q_PROPERTY(bool checking READ checking NOTIFY changed)

  public:
    explicit WaveApplication(QObject* parent = nullptr);
    ~WaveApplication() override;
    QString configuredPath() const {
        return configured_path_;
    }
    QString editorPath() const {
        return editor_path_;
    }
    QString rendererPath() const {
        return renderer_path_;
    }
    QString errorText() const {
        return error_;
    }
    QString environmentPath() const;
    bool checking() const {
        return checking_;
    }
    QStringList candidates() const;
    static QStringList savedCandidates();
    static QString find(const QStringList& paths, bool requireRenderer = false);

    Q_INVOKABLE void refresh();
    Q_INVOKABLE void setPath(const QString& path);
    Q_INVOKABLE void chooseFile(const QUrl& file);

  signals:
    void changed();

  private:
    struct Detection {
        QString editor;
        QString renderer;
    };
    void check(const QString& path, bool save);
    QFutureWatcher<Detection> watcher_;
    QString configured_path_, editor_path_, renderer_path_, error_, requested_path_;
    bool checking_ = false;
    bool save_request_ = false;
};
