#include "wave_application.hpp"

#include <QCoreApplication>
#include <QEventLoop>
#include <QFile>
#include <QStandardPaths>
#include <QTemporaryDir>
#include <QTimer>
#include <iostream>

namespace {
bool waitForCheck(WaveApplication& wave) {
    if (!wave.checking())
        return true;
    QEventLoop loop;
    QObject::connect(&wave, &WaveApplication::changed, &loop, [&] {
        if (!wave.checking())
            loop.quit();
    });
    QTimer::singleShot(7000, &loop, &QEventLoop::quit);
    loop.exec();
    return !wave.checking();
}
} // namespace

int main(int argc, char** argv) {
    QTemporaryDir home;
    if (!home.isValid())
        return 1;
    qputenv("CFFIXED_USER_HOME", home.path().toUtf8());
    qputenv("XDG_CONFIG_HOME", home.path().toUtf8());
    qunsetenv("ECHO_WAVE_BINARY");
    QCoreApplication app(argc, argv);
    app.setOrganizationName("EchoTest");
    app.setApplicationName("WavePathTest");
    if (!QStandardPaths::writableLocation(QStandardPaths::AppConfigLocation).startsWith(home.path() + '/')) {
        std::cerr << "configuration is outside the isolated test home\n";
        return 1;
    }
    const QString portableWave = home.filePath("Wave With Spaces");
    QFile runner(portableWave);
    if (!runner.open(QIODevice::WriteOnly)
        || runner.write(R"(#!/bin/sh
[ "$1" = --editor-stdio ] && [ "$2" = --capabilities ] || exit 1
printf '%s\n' '{"ok":true,"schema_version":1,"session_owner":"exclusive_tool_process","discovery_creates_session":false,"vox_dubbing_schema":"echo.vox-dubbing-request/1","listening_render_schema":1}'
)") <= 0 || !runner.setPermissions(QFile::ReadOwner | QFile::WriteOwner | QFile::ExeOwner))
        return 1;
    runner.close();

    WaveApplication wave;
    if (!wave.configuredPath().isEmpty())
        return 1;
    wave.setPath(portableWave);
    if (!waitForCheck(wave) || !wave.errorText().isEmpty() || wave.configuredPath() != portableWave
        || wave.editorPath() != portableWave || wave.rendererPath() != portableWave)
        return 1;
    WaveApplication reopened;
    if (reopened.configuredPath() != portableWave
        || WaveApplication::find(WaveApplication::savedCandidates(), true) != portableWave)
        return 1;
    reopened.setPath(home.filePath("missing Wave"));
    if (!waitForCheck(reopened) || reopened.errorText().isEmpty() || reopened.configuredPath() != portableWave
        || WaveApplication::savedCandidates() != QStringList{portableWave})
        return 1;
    return 0;
}
