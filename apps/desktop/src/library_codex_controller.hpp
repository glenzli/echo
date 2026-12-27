#pragma once

#include <QObject>
#include <QSettings>
#include <QStringList>
#include <QTimer>
#include <QVariant>

#include <limits>
#include <memory>

class LibraryCodexController final : public QObject {
    Q_OBJECT
    Q_PROPERTY(bool allowed READ allowed NOTIFY accessChanged)
    Q_PROPERTY(bool externalConnected READ externalConnected NOTIFY accessChanged)
    Q_PROPERTY(bool busy READ busy NOTIFY changed)
    Q_PROPERTY(QString status READ status NOTIFY changed)
    Q_PROPERTY(QString errorCode READ errorCode NOTIFY changed)
    Q_PROPERTY(QString externalError READ externalError NOTIFY accessChanged)
    Q_PROPERTY(QString executable READ executable WRITE setExecutable NOTIFY changed)
    Q_PROPERTY(QString model READ model WRITE setModel NOTIFY changed)
    Q_PROPERTY(QString effort READ effort WRITE setEffort NOTIFY changed)
    Q_PROPERTY(QVariantList models READ models NOTIFY changed)
    Q_PROPERTY(QVariantList messages READ messages NOTIFY changed)
    Q_PROPERTY(QVariantList activity READ activity NOTIFY changed)
    Q_PROPERTY(QVariantMap library READ library NOTIFY libraryChanged)

  public:
    explicit LibraryCodexController(QString catalog, QString endpoint, QObject* parent = nullptr);
    ~LibraryCodexController() override;

    bool allowed() const {
        return allowed_;
    }
    bool externalConnected() const {
        return external_connected_;
    }
    bool busy() const {
        return busy_;
    }
    QString status() const {
        return status_;
    }
    QString errorCode() const {
        return error_;
    }
    QString externalError() const {
        return external_error_;
    }
    QString executable() const {
        return executable_;
    }
    QString model() const {
        return model_;
    }
    QString effort() const {
        return effort_;
    }
    QVariantList models() const {
        return models_;
    }
    QVariantList messages() const {
        return messages_;
    }
    QVariantList activity() const {
        return activity_;
    }
    QVariantMap library() const {
        return library_;
    }

    void setExecutable(const QString& value);
    void setModel(const QString& model);
    void setEffort(const QString& effort);
    void setRuntimeEndpoint(const QString& endpoint);

    Q_INVOKABLE void setAllowed(bool allowed);
    Q_INVOKABLE void discover();
    Q_INVOKABLE bool send(const QString& text);
    Q_INVOKABLE void stop();
    Q_INVOKABLE void newConversation();
    Q_INVOKABLE void setExternalConnected(bool connected);
    Q_INVOKABLE void setScope(const QStringList& ids, int revision, const QString& selected);
    Q_INVOKABLE void setSelected(const QString& selected);
    Q_INVOKABLE QVariantMap takeProposal(const QString& id, bool approved);
    Q_INVOKABLE void reportProposal(const QString& id, bool applied);

  signals:
    void changed();
    void accessChanged();
    void libraryChanged();

  private:
    struct Host;
    void run(const QString& text);
    void poll();
    void adoptModels(const QVariantList& models);
    QVariantMap modelEntry(const QString& name) const;
    void appendMessage(const QString& role, const QString& text);
    void refreshScope();
    void resetRequest();

    std::shared_ptr<Host> host_;
    QSettings settings_;
    QTimer timer_;
    QString endpoint_;
    QStringList ids_;
    QString selected_;
    int revision_ = -1;
    quint64 generation_ = 0;
    bool allowed_ = false;
    bool external_connected_ = false;
    bool busy_ = false;
    QString status_;
    QString error_;
    QString external_error_;
    QString executable_;
    QString model_;
    QString effort_;
    QVariantList models_;
    QVariantList messages_;
    QVariantList activity_;
    QVariantMap library_;
    quint64 last_view_version_ = std::numeric_limits<quint64>::max();
    QByteArray last_progress_;
};
