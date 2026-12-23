#include "wave_library_controller.hpp"
#include "echo-desktop-bridge/src/editor_session/wave_library.rs.h"
#include "rust/cxx.h"

#include <QDir>
#include <QFileInfo>
#include <QJsonDocument>
#include <QJsonObject>
#include <QProcess>
#include <QProcessEnvironment>
#include <QStandardPaths>
#include <QTemporaryDir>
#include <QtConcurrent>

namespace {
QStringList candidates() {
    const QString configured = qEnvironmentVariable("ECHO_WAVE_BINARY");
    if (!configured.isEmpty())
        return {configured};
    const QString home = QDir::homePath();
    return {
        QStringLiteral("/Applications/Wave.app/Contents/MacOS/Wave"),
        home + QStringLiteral("/Applications/Wave.app/Contents/MacOS/Wave"),
        home + QStringLiteral("/lab/.wave-local-build/current-debug/Wave.app/Contents/MacOS/Wave")
    };
}
bool compatible(const QString& executable) {
    const QFileInfo file(executable);
    if (!file.isAbsolute() || !file.isFile() || !file.isExecutable())
        return false;
    // The Wave contract is side-effect-free and distinguishes the independent
    // product from older Echo executables that handled --edit differently.
    QProcess probe;
    auto env = QProcessEnvironment::systemEnvironment();
    env.insert(QStringLiteral("QT_QPA_PLATFORM"), QStringLiteral("offscreen"));
    probe.setProcessEnvironment(env);
    probe.setWorkingDirectory(QDir::tempPath());
    probe.start(executable, {QStringLiteral("--editor-stdio"), QStringLiteral("--capabilities")});
    if (!probe.waitForStarted(1500) || !probe.waitForFinished(4000)) {
        probe.kill();
        probe.waitForFinished(1000);
        return false;
    }
    const auto cap = QJsonDocument::fromJson(probe.readAllStandardOutput()).object();
    return probe.exitStatus() == QProcess::NormalExit && probe.exitCode() == 0
           && cap.value("ok").toBool() && cap.value("schema_version").toInt() == 1
           && cap.value("session_owner").toString() == "exclusive_tool_process"
           && cap.value("discovery_creates_session").isBool()
           && !cap.value("discovery_creates_session").toBool()
           && cap.value("vox_dubbing_schema").toString() == "echo.vox-dubbing-request/1";
}
} // namespace

WaveLibraryController::WaveLibraryController(QString catalog, QString cache, QObject* parent) :
    QObject(parent), catalog_(QFileInfo(catalog).absoluteFilePath()),
    cache_(QFileInfo(cache).absoluteFilePath()) {
    connect(&watcher_, &QFutureWatcher<Reply>::finished, this, [this] {
        const auto reply = watcher_.result();
        if (!reply.error.isEmpty()) {
            updateNotice(tr("Could not prepare the Wave editing copy: %1").arg(reply.error));
        } else {
            start({QStringLiteral("--project"), reply.path});
        }
        emit stateChanged();
    });
}
WaveLibraryController::~WaveLibraryController() {
    watcher_.waitForFinished();
}
void WaveLibraryController::updateNotice(const QString& notice) {
    notice_ = notice;
    emit stateChanged();
}
bool WaveLibraryController::available() {
    binary_.clear();
    for (const auto& candidate : candidates()) {
        if (compatible(candidate)) {
            binary_ = candidate;
            return true;
        }
    }
    updateNotice(tr("Wave is unavailable. Install Wave or set ECHO_WAVE_BINARY."));
    return false;
}
void WaveLibraryController::start(const QStringList& arguments) {
    if (binary_.isEmpty() && !available())
        return;
    if (QProcess::startDetached(binary_, arguments, QDir::tempPath()))
        updateNotice(tr("Opened Wave. Export finished audio and collect it here."));
    else
        updateNotice(tr("Wave could not be opened."));
}
void WaveLibraryController::openEditor() {
    if (!busy() && available())
        start({QStringLiteral("--edit")});
}
void WaveLibraryController::openProject(const QUrl& path) {
    if (busy())
        return;
    if (!path.isLocalFile() || !QFileInfo(path.toLocalFile()).isFile()) {
        updateNotice(tr("Choose a local editing project."));
        return;
    }
    if (available())
        start({QStringLiteral("--project"), path.toLocalFile()});
}
void WaveLibraryController::openSelection(
    const QVariantList& assets,
    const QString& layout,
    const QString& name
) {
    if (assets.isEmpty() || busy())
        return;
    if (assets.size() == 1) {
        const auto asset = assets.first().toMap();
        if (!asset.value("assemblyId").toString().isEmpty()) {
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
            || !asset.value("assemblyId").toString().isEmpty()) {
            updateNotice(tr("Select available source recordings to arrange in Wave."));
            return;
        }
        sources.append(
            QVariantMap{
                {"id", asset.value("id").toString()},
                {"revision", asset.value("adjustmentRevision").toLongLong()}
            }
        );
    }
    QVariantMap request{{"sources", sources}, {"name", name.isEmpty() ? tr("Editing copy") : name}};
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
    if (!available())
        return;
    const auto payload = QJsonDocument::fromVariant(request).toJson(QJsonDocument::Compact);
    const QString catalog = catalog_, cache = cache_;
    watcher_.setFuture(QtConcurrent::run([catalog, cache, payload] {
        Reply reply;
        // Keep the portable source copy after app exit so Wave can safely
        // recover it even if the processes open/close in a different order.
        const QString storage = QDir(QFileInfo(catalog).absolutePath()).filePath("wave-handoffs");
        if (!QDir().mkpath(storage)) {
            reply.error = QStringLiteral("cannot create handoff directory");
            return reply;
        }
        QTemporaryDir directory(QDir(storage).filePath("project-XXXXXX"));
        if (!directory.isValid()) {
            reply.error = QStringLiteral("cannot create private project directory");
            return reply;
        }
        try {
            const auto output = echo::wave_library::export_wave_project(
                catalog.toStdString(),
                cache.toStdString(),
                directory.path().toStdString(),
                payload.toStdString()
            );
            reply.path = QString::fromUtf8(output.data(), static_cast<qsizetype>(output.size()));
            directory.setAutoRemove(false);
        } catch (const rust::Error& error) {
            reply.error = QString::fromUtf8(error.what());
        }
        return reply;
    }));
    updateNotice(tr("Preparing a private editing copy…"));
}
void WaveLibraryController::collect(const QList<QUrl>& files, bool memory) {
    if (files.isEmpty())
        return;
    QStringList failures;
    int count = 0;
    for (const auto& file : files) {
        if (!file.isLocalFile()) {
            failures.append(tr("Choose a local audio file."));
            continue;
        }
        try {
            echo::wave_library::queue_wave_collection(
                catalog_.toStdString(),
                file.toLocalFile().toStdString(),
                memory
            );
            ++count;
        } catch (const rust::Error& error) {
            failures.append(QString::fromUtf8(error.what()));
        }
    }
    QString status = tr("Queued %1 audio file(s) for the collection.").arg(count);
    if (!failures.isEmpty())
        status += "\n" + failures.join("\n");
    updateNotice(status);
}
