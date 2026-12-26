#include "wave_collection_controller.hpp"
#include "echo-desktop-bridge/src/editor_session/wave_library.rs.h"
#include "rust/cxx.h"

#include <QFileInfo>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QtConcurrent>

namespace {
QJsonArray parseArray(const rust::String& json) {
    return QJsonDocument::fromJson(QByteArray(json.data(), static_cast<qsizetype>(json.size())))
        .array();
}
} // namespace

WaveCollectionController::WaveCollectionController(QString catalog, QObject* parent) :
    QObject(parent), catalog_(QFileInfo(catalog).absoluteFilePath()) {
    poll_.setInterval(350);
    connect(&poll_, &QTimer::timeout, this, &WaveCollectionController::checkJobs);
    connect(&admission_, &QFutureWatcher<Admission>::finished, this, [this] {
        auto result = admission_.result();
        failures_ = std::move(result.failures);
        pending_ = std::move(result.jobs);
        busy_ = !pending_.isEmpty();
        if (busy_)
            poll_.start();
        updateNotice();
    });
}

WaveCollectionController::~WaveCollectionController() {
    admission_.waitForFinished();
}

void WaveCollectionController::collect(
    const QList<QUrl>& files,
    bool memory,
    const QVariantList& sources,
    const QString& editingCopy
) {
    if (busy_ || files.isEmpty())
        return;
    const auto encoded = QJsonDocument::fromVariant(sources).toJson(QJsonDocument::Compact);
    busy_ = true;
    collected_ = 0;
    failures_.clear();
    notice_ = tr("Preparing audio from Wave…");
    emit stateChanged();
    admission_.setFuture(
        QtConcurrent::run([catalog = catalog_, files, memory, encoded, editingCopy] {
            Admission result;
            for (const auto& file : files) {
                if (!file.isLocalFile()) {
                    result.failures.append(tr("Choose a local audio file."));
                    continue;
                }
                const auto name = file.fileName();
                try {
                    const auto id = echo::wave_library::queue_wave_collection(
                        catalog.toStdString(),
                        file.toLocalFile().toStdString(),
                        memory,
                        encoded.toStdString(),
                        editingCopy.toStdString()
                    );
                    result.jobs.append(
                        {QString::fromUtf8(id.data(), static_cast<qsizetype>(id.size())), name}
                    );
                } catch (const rust::Error& error) {
                    result.failures.append(
                        tr("Could not collect %1: %2").arg(name, QString::fromUtf8(error.what()))
                    );
                }
            }
            return result;
        })
    );
}

void WaveCollectionController::checkJobs() {
    QJsonArray ids;
    for (const auto& job : pending_)
        ids.append(job.id);
    QJsonArray rows;
    try {
        rows = parseArray(
            echo::wave_library::wave_collection_status(
                catalog_.toStdString(),
                QJsonDocument(ids).toJson(QJsonDocument::Compact).toStdString()
            )
        );
    } catch (const rust::Error& error) {
        qWarning("Cannot read Wave collection progress: %s", error.what());
        return;
    }
    if (rows.size() != pending_.size())
        return;
    const auto previousCount = pending_.size();
    for (qsizetype index = rows.size(); index-- > 0;) {
        const auto status = rows.at(index).toObject();
        const auto state = status.value("state").toString();
        if (state == "done") {
            ++collected_;
        } else if (state == "failed") {
            failures_.append(
                tr("Could not collect %1: %2")
                    .arg(
                        pending_.at(index).name,
                        status.value("error").toString(tr("Collection did not finish."))
                    )
            );
        } else {
            continue;
        }
        pending_.removeAt(index);
    }
    if (pending_.size() == previousCount)
        return;
    if (pending_.isEmpty()) {
        poll_.stop();
        busy_ = false;
        if (collected_ > 0)
            emit libraryChanged();
    }
    updateNotice();
}

void WaveCollectionController::updateNotice() {
    if (pending_.isEmpty() && collected_ == 0 && !failures_.isEmpty()) {
        notice_ = failures_.join("\n");
        emit stateChanged();
        return;
    }
    notice_ = pending_.isEmpty() ? tr("Collected %1 audio file(s).").arg(collected_)
                                 : tr("Collecting %1 audio file(s)…").arg(pending_.size());
    if (!failures_.isEmpty())
        notice_ += "\n" + failures_.join("\n");
    emit stateChanged();
}

QVariantList WaveCollectionController::relatedSounds(const QString& id, int offset) const {
    if (id.isEmpty() || offset < 0)
        return {};
    try {
        return parseArray(
                   echo::wave_library::related_wave_sounds(
                       catalog_.toStdString(),
                       id.toStdString(),
                       static_cast<quint32>(offset)
                   )
        )
            .toVariantList();
    } catch (const rust::Error& error) {
        qWarning("Cannot read Wave relationships: %s", error.what());
        return {};
    }
}

bool WaveCollectionController::removeRelation(const QVariantMap& relation) {
    const QVariant source = relation.value("source");
    const auto result = relation.value("result").toString();
    try {
        echo::wave_library::remove_wave_return(
            catalog_.toStdString(),
            result.toStdString(),
            QJsonDocument::fromVariant(source).toJson(QJsonDocument::Compact).toStdString()
        );
    } catch (const rust::Error& error) {
        qWarning("Cannot remove Wave relationship: %s", error.what());
        return false;
    }
    emit libraryChanged();
    return true;
}
