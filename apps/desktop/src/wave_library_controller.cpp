#include "wave_library_controller.hpp"
#include "echo-desktop-bridge/src/editor_session/wave_library.rs.h"
#include "rust/cxx.h"
#include "wave_application.hpp"

#include <QDir>
#include <QFileInfo>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QProcess>
#include <QTemporaryDir>
#include <QtConcurrent>
#include <stdexcept>

WaveLibraryController::WaveLibraryController(
    QString catalog,
    QString cache,
    WaveApplication& wave,
    QObject* parent
) :
    QObject(parent), wave_(wave), catalog_(QFileInfo(catalog).absoluteFilePath()),
    cache_(QFileInfo(cache).absoluteFilePath()) {
    connect(&watcher_, &QFutureWatcher<Reply>::finished, this, [this] {
        const auto reply = watcher_.result();
        busy_ = false;
        if (!reply.error.isEmpty()) {
            updateNotice(tr("Could not prepare the Wave editing copy: %1").arg(reply.error));
        } else if (reply.binary.isEmpty()) {
            updateNotice(tr("Wave is unavailable. Check the Wave path in Settings."));
        } else if (QProcess::startDetached(reply.binary, reply.arguments, QDir::tempPath())) {
            updateNotice(tr("Opened Wave. Save your work, then import it into Echo."));
        } else {
            updateNotice(tr("Wave could not be opened."));
        }
    });
}
WaveLibraryController::~WaveLibraryController() {
    watcher_.waitForFinished();
}
void WaveLibraryController::updateNotice(const QString& notice) {
    notice_ = notice;
    emit stateChanged();
}
void WaveLibraryController::launch(QStringList arguments, std::function<QString()> prepareProject) {
    if (busy())
        return;
    busy_ = true;
    updateNotice(prepareProject ? tr("Preparing a private editing copy…") : tr("Opening Wave…"));
    watcher_.setFuture(
        QtConcurrent::run([programs = wave_.candidates(),
                           arguments = std::move(arguments),
                           prepareProject = std::move(prepareProject)]() mutable {
            const auto program = WaveApplication::find(programs);
            if (program.isEmpty())
                return Reply{};
            try {
                if (prepareProject)
                    arguments.append(prepareProject());
            } catch (const std::exception& error) {
                return Reply{{}, {}, QString::fromUtf8(error.what())};
            }
            return Reply{program, std::move(arguments), {}};
        })
    );
}
std::optional<int> WaveLibraryController::dispatchEditorCommand(const QStringList& arguments) {
    QStringList request = arguments.mid(1);
    const QString first = request.value(0);
    const QString extension = QFileInfo(first).suffix().toLower();
    if (first == "--resume-editor") {
        qWarning("%s", qPrintable(tr("Open saved projects in Wave.")));
        return 2;
    }
    if (first == "--project" && request.size() == 2)
        request[1] = QFileInfo(request[1]).absoluteFilePath();
    else if (first == "--edit") {
        for (qsizetype index = 1; index < request.size(); ++index)
            request[index] = QFileInfo(request[index]).absoluteFilePath();
    } else if (request.size() == 1 && (extension == "wave" || extension == "echo"))
        request = {QStringLiteral("--project"), QFileInfo(first).absoluteFilePath()};
    else if (first == "--project") {
        qWarning("%s", qPrintable(tr("Choose a local editing project.")));
        return 2;
    } else {
        return std::nullopt;
    }
    const auto program = WaveApplication::find(WaveApplication::savedCandidates());
    if (program.isEmpty()) {
        qWarning("%s", qPrintable(tr("Wave is unavailable. Check the Wave path in Settings.")));
        return 2;
    }
    return QProcess::startDetached(program, request, QDir::tempPath()) ? 0 : 2;
}
void WaveLibraryController::openProject(const QUrl& path) {
    if (busy())
        return;
    if (!path.isLocalFile() || !QFileInfo(path.toLocalFile()).isFile()) {
        updateNotice(tr("Choose a local editing project."));
        return;
    }
    launch({QStringLiteral("--project"), path.toLocalFile()});
}

QVariantList WaveLibraryController::recentEditingCopies(int offset) const {
    if (offset < 0)
        return {};
    try {
        const auto json = echo::wave_library::recent_editing_copies(
            catalog_.toStdString(),
            static_cast<quint32>(offset)
        );
        return QJsonDocument::fromJson(QByteArray(json.data(), static_cast<qsizetype>(json.size())))
            .array()
            .toVariantList();
    } catch (const rust::Error& error) {
        qWarning("Cannot read Wave editing copies: %s", error.what());
        return {};
    }
}

void WaveLibraryController::openSelection(
    const QVariantList& assets,
    const QString& layout,
    const QString& name
) {
    if (assets.isEmpty() || busy())
        return;
    QString librarySound;
    if (assets.size() == 1) {
        const auto asset = assets.first().toMap();
        const auto playback = asset.value("playbackAssetId").toString();
        if (!playback.isEmpty() && playback != asset.value("id").toString())
            librarySound = asset.value("id").toString();
        else if (!asset.value("assemblyId").toString().isEmpty()) {
            openAssembly(
                asset.value("assemblyId").toString(),
                asset.value("assemblyRevisionId").toLongLong()
            );
            return;
        }
    }
    QVariantList sources;
    for (const auto& item : assets) {
        const auto asset = item.toMap();
        if (asset.value("pathStatus").toString() != "present"
            || (librarySound.isEmpty() && !asset.value("assemblyId").toString().isEmpty())) {
            updateNotice(tr("Select available source recordings to arrange in Wave."));
            return;
        }
        sources.append(
            QVariantMap{
                {"id",
                 librarySound.isEmpty() ? asset.value("id").toString()
                                        : asset.value("playbackAssetId").toString()},
                {"revision", asset.value("adjustmentRevision").toLongLong()}
            }
        );
    }
    QVariantMap request{{"sources", sources}, {"name", name.isEmpty() ? tr("Editing copy") : name}};
    if (!librarySound.isEmpty())
        request.insert("library_sound", librarySound);
    if (!layout.isEmpty())
        request.insert("layout", layout);
    exportSelection(request);
}
void WaveLibraryController::openAssembly(const QString& id, qint64 revision) {
    if (busy())
        return;
    exportSelection(
        {{"sources", QVariantList{}},
         {"assembly_id", id},
         {"assembly_revision", revision},
         {"name", tr("Editing copy")}}
    );
}
void WaveLibraryController::exportSelection(const QVariantMap& request) {
    const auto payload = QJsonDocument::fromVariant(request).toJson(QJsonDocument::Compact);
    const QString catalog = catalog_, cache = cache_;
    launch({QStringLiteral("--project")}, [catalog, cache, payload] {
        // Keep the portable source copy after app exit so Wave can safely
        // recover it even if the processes open/close in a different order.
        const QString storage = QDir(QFileInfo(catalog).absolutePath()).filePath("wave-handoffs");
        if (!QDir().mkpath(storage))
            throw std::runtime_error("cannot create handoff directory");
        QTemporaryDir directory(QDir(storage).filePath("project-XXXXXX"));
        if (!directory.isValid())
            throw std::runtime_error("cannot create private project directory");
        const auto output = echo::wave_library::export_wave_project(
            catalog.toStdString(),
            cache.toStdString(),
            directory.path().toStdString(),
            payload.toStdString()
        );
        directory.setAutoRemove(false);
        return QString::fromUtf8(output.data(), static_cast<qsizetype>(output.size()));
    });
}
