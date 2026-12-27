//! Runs local bookmark catalog operations and original verification off the GUI thread.
#pragma once

#include "echo-desktop-bridge/src/lib.rs.h"

#include <QObject>
#include <QUrl>
#include <QVariantMap>
#include <memory>

class PassageLibraryController : public QObject {
    Q_OBJECT
    Q_PROPERTY(bool busy READ busy NOTIFY busyChanged)

  public:
    explicit PassageLibraryController(rust::Box<echo::desktop::PassageLibrary> library);

    bool busy() const {
        return busy_;
    }
    Q_INVOKABLE void request(const QString& action, const QVariantMap& fields);
    Q_INVOKABLE void relocate(qint64 bookmarkId, const QUrl& file);
    Q_INVOKABLE bool checkpoint(qint64 queueId, qint64 bookmarkId, qint64 sourceMillis);

  signals:
    void busyChanged();
    void finished(const QString& action, const QVariantMap& result);
    void originalRelocated();

  private:
    std::shared_ptr<rust::Box<echo::desktop::PassageLibrary>> library_;
    bool busy_ = false;
};
