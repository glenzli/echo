#include "wave_application.hpp"

#include <QDir>
#include <QFileInfo>
#include <QJsonDocument>
#include <QJsonObject>
#include <QProcess>
#include <QProcessEnvironment>
#include <QSettings>
#include <QStandardPaths>
#include <QtConcurrent>

namespace {
constexpr auto wavePathKey = "external/wavePath";

QString settingsFile() {
    return QStandardPaths::writableLocation(QStandardPaths::AppConfigLocation) + "/echo.conf";
}

QString savedPath() {
    const QSettings settings(settingsFile(), QSettings::IniFormat);
    return settings.value(wavePathKey).toString();
}

QString executableFor(const QString& path) {
    const QFileInfo file(path);
#ifdef Q_OS_MACOS
    if (file.isDir() && file.suffix().compare("app", Qt::CaseInsensitive) == 0)
        return path + "/Contents/MacOS/Wave";
#endif
    return path;
}

QStringList candidatesFor(const QString& configured) {
    const auto environment = qEnvironmentVariable("ECHO_WAVE_BINARY").trimmed();
    if (!environment.isEmpty() || !configured.isEmpty())
        return {executableFor(environment.isEmpty() ? configured : environment)};
    QStringList paths;
#ifdef Q_OS_MACOS
    const auto home = QDir::homePath();
    paths = {
        "/Applications/Wave.app/Contents/MacOS/Wave",
        home + "/Applications/Wave.app/Contents/MacOS/Wave",
        home + "/lab/.wave-local-build/current-debug/Wave.app/Contents/MacOS/Wave"
    };
#endif
    const auto executable = QStandardPaths::findExecutable(QStringLiteral("Wave"));
    if (!executable.isEmpty() && !paths.contains(executable))
        paths.append(executable);
    return paths;
}

QJsonObject capabilities(const QString& path) {
    const QFileInfo file(path);
    if (!file.isAbsolute() || !file.isFile() || !file.isExecutable())
        return {};
    QProcess probe;
    auto env = QProcessEnvironment::systemEnvironment();
    env.insert("QT_QPA_PLATFORM", "offscreen");
    probe.setProcessEnvironment(env);
    probe.setWorkingDirectory(QDir::tempPath());
    probe.start(path, {"--editor-stdio", "--capabilities"});
    if (!probe.waitForStarted(1500) || !probe.waitForFinished(4000)) {
        probe.kill();
        probe.waitForFinished(1000);
        return {};
    }
    const auto reply = QJsonDocument::fromJson(probe.readAllStandardOutput()).object();
    if (probe.exitStatus() != QProcess::NormalExit || probe.exitCode() != 0
        || !reply.value("ok").toBool() || reply.value("schema_version").toInt() != 1
        || reply.value("session_owner").toString() != "exclusive_tool_process"
        || !reply.value("discovery_creates_session").isBool()
        || reply.value("discovery_creates_session").toBool()
        || reply.value("vox_dubbing_schema").toString() != "echo.vox-dubbing-request/1")
        return {};
    return reply;
}
} // namespace

WaveApplication::WaveApplication(QObject* parent) : QObject(parent), configured_path_(savedPath()) {
    connect(&watcher_, &QFutureWatcher<Detection>::finished, this, [this] {
        const auto detected = watcher_.result();
        checking_ = false;
        if (save_request_ && !requested_path_.isEmpty() && detected.editor.isEmpty()) {
            error_ = tr("The selected path does not open a compatible Wave app.");
        } else {
            if (save_request_) {
                QSettings settings(settingsFile(), QSettings::IniFormat);
                settings.setValue(wavePathKey, requested_path_);
                settings.sync();
                if (settings.status() != QSettings::NoError) {
                    error_ = tr("Could not save the Wave path.");
                    emit changed();
                    return;
                }
                configured_path_ = requested_path_;
            }
            editor_path_ = detected.editor;
            renderer_path_ = detected.renderer;
        }
        emit changed();
    });
}

WaveApplication::~WaveApplication() {
    watcher_.waitForFinished();
}

QString WaveApplication::environmentPath() const {
    return qEnvironmentVariable("ECHO_WAVE_BINARY").trimmed();
}

QStringList WaveApplication::savedCandidates() {
    return candidatesFor(savedPath());
}
QStringList WaveApplication::candidates() const {
    return candidatesFor(configured_path_);
}

QString WaveApplication::find(const QStringList& paths, bool requireRenderer) {
    for (const auto& path : paths) {
        const auto info = capabilities(path);
        if (!info.isEmpty()
            && (!requireRenderer || info.value("listening_render_schema").toInt() == 1))
            return path;
    }
    return {};
}

void WaveApplication::refresh() {
    check(configured_path_, false);
}

void WaveApplication::chooseFile(const QUrl& file) {
    if (file.isLocalFile())
        setPath(file.toLocalFile());
}

void WaveApplication::setPath(const QString& path) {
    if (checking_ || !environmentPath().isEmpty())
        return;
    const auto trimmed = path.trimmed();
    if (!trimmed.isEmpty() && !QDir::isAbsolutePath(trimmed)) {
        error_ = tr("Enter an absolute path to the Wave app.");
        emit changed();
        return;
    }
    check(trimmed.isEmpty() ? trimmed : QDir::cleanPath(trimmed), true);
}

void WaveApplication::check(const QString& path, bool save) {
    if (checking_)
        return;
    error_.clear();
    requested_path_ = path;
    save_request_ = save;
    checking_ = true;
    const auto paths = candidatesFor(path);
    watcher_.setFuture(QtConcurrent::run([paths] {
        Detection result;
        for (const auto& candidate : paths) {
            const auto info = capabilities(candidate);
            if (info.isEmpty())
                continue;
            if (result.editor.isEmpty())
                result.editor = candidate;
            if (info.value("listening_render_schema").toInt() == 1) {
                result.renderer = candidate;
                break;
            }
        }
        return result;
    }));
    emit changed();
}
