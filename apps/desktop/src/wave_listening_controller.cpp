#include "wave_listening_controller.hpp"
#include "echo-desktop-bridge/src/editor_session/wave_library.rs.h"
#include "rust/cxx.h"
#include "wave_application.hpp"
#include <QFile>
#include <QFileInfo>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QProcess>
#include <QTemporaryDir>
#include <QtConcurrent>
#include <stdexcept>

namespace {
QJsonDocument decode(const rust::String& json) {
    return QJsonDocument::fromJson(QByteArray(json.data(), static_cast<qsizetype>(json.size())));
}

void captureProject(
    const QString& source,
    const QString& snapshot,
    const std::atomic_bool& stopping
) {
    QFile input(source), output(snapshot);
    if (!input.open(QIODevice::ReadOnly) || !output.open(QIODevice::WriteOnly))
        throw std::runtime_error("cannot read saved Wave project");
    while (!input.atEnd() && !stopping.load()) {
        const auto bytes = input.read(1024 * 1024);
        if (bytes.isEmpty() || output.write(bytes) != bytes.size())
            throw std::runtime_error("cannot capture saved Wave project");
    }
    if (stopping.load() || !output.flush())
        throw std::runtime_error("the listening render was interrupted");
}

void renderPreview(
    const QString& binary,
    const QString& snapshot,
    const QString& audio,
    const std::atomic_bool& stopping
) {
    QProcess wave;
    wave.start(binary, {"--editor-stdio", "--render-listening", snapshot, audio});
    if (!wave.waitForStarted(4000))
        throw std::runtime_error("cannot start the Wave renderer");
    while (wave.state() != QProcess::NotRunning && !stopping.load())
        wave.waitForFinished(250);
    if (stopping.load()) {
        wave.kill();
        wave.waitForFinished(1000);
        throw std::runtime_error("the listening render was interrupted");
    }
    const auto receipt = QJsonDocument::fromJson(wave.readAllStandardOutput()).object();
    if (wave.exitStatus() != QProcess::NormalExit || wave.exitCode() != 0
        || receipt.value("schema_version").toInt() != 1 || !receipt.value("ok").toBool()
        || receipt.value("command").toString() != "render_listening") {
        const QString message = receipt.value("error").toObject().value("message").toString();
        throw std::runtime_error(
            message.isEmpty() ? "Wave did not deliver a listening render" : message.toStdString()
        );
    }
}
} // namespace

WaveListeningController::WaveListeningController(
    QString catalog,
    WaveApplication& wave,
    QObject* parent
) : QObject(parent), wave_(wave), catalog_(QFileInfo(catalog).absoluteFilePath()) {
    connect(&watcher_, &QFutureWatcher<QString>::finished, this, [this] {
        busy_ = false;
        const auto error = watcher_.result();
        notice_ = error.isEmpty()
                      ? tr("Listening version is ready.")
                      : tr("Wave could not prepare the listening version: %1").arg(error);
        emit libraryChanged();
        emit stateChanged();
    });
}

WaveListeningController::~WaveListeningController() {
    stopping_.store(true);
    watcher_.waitForFinished();
}

void WaveListeningController::render(
    const QUrl& project,
    bool memory,
    bool keepProject,
    const QVariantList& sources,
    const QString& editingCopy,
    const QString& currentProject
) {
    if (busy())
        return;
    QJsonObject request{
        {"path", project.toLocalFile()},
        {"sources", QJsonArray::fromVariantList(sources)},
        {"memory", memory},
        {"retain_project", keepProject}
    };
    if (!editingCopy.isEmpty())
        request.insert("editing_copy", editingCopy);
    if (!currentProject.isEmpty())
        request.insert("project", currentProject);
    const auto catalog = catalog_.toStdString();
    QJsonObject record;
    try {
        record = decode(
                     echo::wave_library::begin_wave_listening(
                         catalog,
                         QJsonDocument(request).toJson(QJsonDocument::Compact).toStdString()
                     )
        )
                     .object();
    } catch (const rust::Error& error) {
        notice_ =
            tr("Could not register the Wave project: %1").arg(QString::fromUtf8(error.what()));
        emit stateChanged();
        return;
    }
    busy_ = true;
    watcher_.setFuture(QtConcurrent::run([this, candidates = wave_.candidates(), catalog, record] {
        const auto id = record.value("id").toString().toStdString();
        const auto attempt = record.value("attempt").toString().toStdString();
        try {
            const QString binary = WaveApplication::find(candidates, true);
            if (binary.isEmpty())
                throw std::runtime_error(
                    qPrintable(tr("A Wave version with background rendering is required."))
                );
            QTemporaryDir directory;
            if (!directory.isValid())
                throw std::runtime_error("cannot create a private render directory");
            const QString snapshot = directory.filePath(QStringLiteral("Saved project.wave"));
            const QString audio = directory.filePath(QStringLiteral("Wave listening.wav"));
            captureProject(record.value("path").toString(), snapshot, stopping_);
            renderPreview(binary, snapshot, audio, stopping_);
            echo::wave_library::finish_wave_listening(
                catalog,
                id,
                attempt,
                snapshot.toStdString(),
                audio.toStdString()
            );
            return QString{};
        } catch (const std::exception& error) {
            try {
                echo::wave_library::fail_wave_listening(catalog, id, attempt, error.what());
            } catch (const rust::Error& catalogError) {
                qWarning("cannot record Wave listening failure: %s", catalogError.what());
            }
            return QString::fromUtf8(error.what());
        }
    }));
    notice_ = tr("Preparing the Wave listening version…");
    emit libraryChanged();
    emit stateChanged();
}

QVariantList WaveListeningController::projects() const {
    try {
        return decode(echo::wave_library::list_wave_listening(catalog_.toStdString()))
            .array()
            .toVariantList();
    } catch (const rust::Error& error) {
        qWarning("cannot list Wave listening projects: %s", error.what());
        return {};
    }
}

void WaveListeningController::update(const QString& id, bool finishAsAudio) {
    for (const auto& value : projects()) {
        const auto project = value.toMap();
        if (project.value("id").toString() == id) {
            render(
                QUrl::fromLocalFile(project.value("path").toString()),
                project.value("memory").toBool(),
                !finishAsAudio && project.value("retain_project").toBool(),
                {},
                {},
                id
            );
            return;
        }
    }
}

QVariantList WaveListeningController::history(const QString& id, int offset) const {
    if (offset < 0)
        return {};
    try {
        return decode(
                   echo::wave_library::wave_listening_history(
                       catalog_.toStdString(),
                       id.toStdString(),
                       static_cast<quint32>(offset)
                   )
        )
            .array()
            .toVariantList();
    } catch (const rust::Error& error) {
        qWarning("cannot list Wave listening history: %s", error.what());
        return {};
    }
}

void WaveListeningController::select(const QString& id, const QString& edition) {
    try {
        echo::wave_library::select_wave_listening(
            catalog_.toStdString(),
            id.toStdString(),
            edition.toStdString()
        );
        notice_ = tr("Default listening version updated.");
        emit libraryChanged();
    } catch (const rust::Error& error) {
        notice_ =
            tr("Could not select the listening version: %1").arg(QString::fromUtf8(error.what()));
    }
    emit stateChanged();
}
