#include "passage_library_controller.hpp"

#include <QFutureWatcher>
#include <QJsonDocument>
#include <QJsonObject>
#include <QtConcurrent/QtConcurrentRun>
#include <utility>

PassageLibraryController::PassageLibraryController(
    rust::Box<echo::desktop::PassageLibrary> library
) : library_(std::make_shared<rust::Box<echo::desktop::PassageLibrary>>(std::move(library))) {}

void PassageLibraryController::relocate(qint64 bookmarkId, const QUrl& file) {
    request(
        QStringLiteral("relocate"),
        {{QStringLiteral("bookmarkId"), bookmarkId}, {QStringLiteral("path"), file.toLocalFile()}}
    );
}

bool PassageLibraryController::checkpoint(qint64 queueId, qint64 bookmarkId, qint64 sourceMillis) {
    return (*library_)->passage_queue_checkpoint(queueId, bookmarkId, sourceMillis);
}

void PassageLibraryController::request(const QString& action, const QVariantMap& fields) {
    if (busy_)
        return;
    busy_ = true;
    emit busyChanged();
    auto payload = QJsonObject::fromVariantMap(fields);
    payload.insert(QStringLiteral("action"), action);
    auto* watcher = new QFutureWatcher<QVariantMap>(this);
    connect(watcher, &QFutureWatcher<QVariantMap>::finished, this, [this, watcher, action] {
        const auto result = watcher->result();
        watcher->deleteLater();
        busy_ = false;
        emit busyChanged();
        if (action == QStringLiteral("relocate") && !result.contains(QStringLiteral("error")))
            emit originalRelocated();
        emit finished(action, result);
    });
    watcher->setFuture(
        QtConcurrent::run([library = library_,
                           raw = QJsonDocument(payload).toJson(QJsonDocument::Compact)] {
            const auto reply = (*library)->passage_library_request(
                rust::Str(raw.constData(), static_cast<std::size_t>(raw.size()))
            );
            return QJsonDocument::fromJson(
                       QByteArray::fromRawData(reply.data(), static_cast<qsizetype>(reply.size()))
            )
                .object()
                .toVariantMap();
        })
    );
}
