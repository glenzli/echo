//! Process startup: open the Library session, register the desktop backend,
//! playback controller, and UI preferences, then load the Audio Space shell.

#include "application_paths.hpp"
#include "assembly_waveform_controller.hpp"
#include "audio_stream_import_controller.hpp"
#include "batch_export_controller.hpp"
#include "click_analysis_controller.hpp"
#include "creative_vfx_presets.hpp"
#include "desktop_backend.hpp"
#include "editor_stdio.hpp"
#include "generated_audio_controller.hpp"
#include "impulse_response_controller.hpp"
#include "independent_editor_controller.hpp"
#include "inference_preferences.hpp"
#include "library_codex_controller.hpp"
#include "library_lookup_controller.hpp"
#include "library_search_assistant_controller.hpp"
#include "loudness_analysis_controller.hpp"
#include "noise_profile_controller.hpp"
#include "passage_library_controller.hpp"
#include "playback_controller.hpp"
#include "render_export_controller.hpp"
#include "rendered_spectral_working_copy_controller.hpp"
#include "selection_transcription_controller.hpp"
#include "semantic_search_controller.hpp"
#include "sound_assembly_controller.hpp"
#include "spectrogram_preview_controller.hpp"
#include "transcript_export_controller.hpp"
#include "ui_preferences.hpp"
#include "wave_application.hpp"
#include "wave_collection_controller.hpp"
#include "wave_library_controller.hpp"
#include "wave_listening_controller.hpp"

#if defined(Q_OS_MACOS)
#include "mac_titlebar.hpp"
#endif

#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QGuiApplication>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQmlEngine>
#include <QQuickWindow>
#include <QTimer>
#include <QUrl>

#include <cstdlib>
#include <iostream>
#include <string>

#include "echo-desktop-bridge/src/lib.rs.h"
#include "rust/cxx.h"

int main(int argc, char* argv[]) {
    for (int index = 1; index < argc; ++index)
        if (std::string_view(argv[index]) == "--editor-stdio")
            return runEditorStdio(argc, argv);
    QGuiApplication application(argc, argv);
    QGuiApplication::setApplicationName(QStringLiteral("Echo"));
    QGuiApplication::setOrganizationName(QStringLiteral("Echo"));
    qputenv("QT_QUICK_CONTROLS_STYLE", "Basic");
    qmlRegisterUncreatableType<UiPreferences>(
        "EchoDesktop",
        0,
        1,
        "UiPreferences",
        "UiPreferences is created by the host application"
    );
    qmlRegisterUncreatableType<InferencePreferences>(
        "EchoDesktop",
        0,
        1,
        "InferencePreferences",
        "InferencePreferences is created by the host application"
    );

    const bool editor_fixture = qEnvironmentVariableIsSet("ECHO_DEBUG_INDEPENDENT_ROOT")
                                && qEnvironmentVariableIsSet("ECHO_DEBUG_INDEPENDENT_REPORT");
    if (!editor_fixture) {
        if (const auto delegated =
                WaveLibraryController::dispatchEditorCommand(application.arguments()))
            return *delegated;
    }
    UiPreferences ui_prefs(application);
    IndependentEditorController independent_editor(editor_fixture);
    if (!independent_editor.prepare()) {
        std::cerr << independent_editor.errorText().toStdString() << std::endl;
        QQmlApplicationEngine errorEngine;
        errorEngine.addImportPath(QStringLiteral("qrc:/"));
        ui_prefs.attachEngine(errorEngine);
        errorEngine.rootContext()->setContextProperty(QStringLiteral("uiPrefs"), &ui_prefs);
        errorEngine.rootContext()->setContextProperty(
            QStringLiteral("startupError"),
            independent_editor.errorText()
        );
        errorEngine.loadFromModule("EchoDesktop", "EditorOpenError");
        if (errorEngine.rootObjects().isEmpty())
            return 1;
        return QGuiApplication::exec();
    }
    const ApplicationPaths default_paths = defaultApplicationPaths();
    const std::string catalog = independent_editor.independent() ? "catalog.sqlite"
                                : argc > 1 ? std::string(argv[1])
                                           : default_paths.catalog_path.toStdString();
    const std::string cache_root = independent_editor.independent() ? "cache"
                                   : argc > 2 ? std::string(argv[2])
                                              : default_paths.cache_root.toStdString();

    try {
        rust::Box<echo::desktop::LibrarySession> session =
            independent_editor.independent() ? echo::desktop::open_editor_session(".")
                                             : echo::desktop::open_session(catalog, cache_root);

        DesktopBackend backend(std::move(session));
        PassageLibraryController passage_library(backend.passageLibrary());
        QObject::connect(
            &passage_library,
            &PassageLibraryController::originalRelocated,
            &backend,
            &DesktopBackend::refresh
        );
        WaveCollectionController wave_collection(QString::fromStdString(catalog));
        QObject::connect(
            &wave_collection,
            &WaveCollectionController::libraryChanged,
            &backend,
            &DesktopBackend::refresh
        );
        WaveApplication wave_app;
        WaveLibraryController wave_library(
            QString::fromStdString(catalog),
            QString::fromStdString(cache_root),
            wave_app
        );
        WaveListeningController wave_listening(QString::fromStdString(catalog), wave_app);
        QObject::connect(
            &wave_listening,
            &WaveListeningController::libraryChanged,
            &backend,
            &DesktopBackend::refresh
        );
        PlaybackController player;
        PlaybackController material_player;
        const auto applyPlaybackVolume = [&] {
            player.setVolume(ui_prefs.playbackVolume() / 100.0);
            material_player.setVolume(ui_prefs.playbackVolume() / 100.0);
        };
        if (!independent_editor.independent()) {
            applyPlaybackVolume();
            QObject::connect(
                &ui_prefs,
                &UiPreferences::playbackVolumeChanged,
                &player,
                applyPlaybackVolume
            );
            QObject::connect(&player, &PlaybackController::volumeChanged, &ui_prefs, [&] {
                ui_prefs.setPlaybackVolume(qRound(player.volume() * 100));
            });
        }
        SoundAssemblyController sound_assembly(backend, player);
        PlaybackController assembly_history_player;
        SoundAssemblyController assembly_history(backend, assembly_history_player);
        AssemblyWaveformController assembly_waveforms(
            QString::fromStdString(catalog),
            QString::fromStdString(cache_root)
        );
        LoudnessAnalysisController loudness_analyzer;
        RenderExportController render_exporter(backend);
        RenderedSpectralWorkingCopyController rendered_spectral_working_copy(backend);
        BatchExportController batch_exporter(backend);
        ImpulseResponseController impulse_response_controller(backend);
        CreativeVfxPresets creative_vfx_presets;
        InferencePreferences inference_prefs(echo::desktop::infer_runtime_credential_available());
        SemanticSearchController semantic_search(
            QString::fromStdString(catalog),
            inference_prefs.runtimeEndpoint()
        );
        LibraryLookupController library_lookup(
            QString::fromStdString(catalog),
            inference_prefs.runtimeEndpoint()
        );
        LibrarySearchAssistantController library_assistant(
            QString::fromStdString(catalog),
            inference_prefs.runtimeEndpoint(),
            ui_prefs.localSearchAssist()
        );
        LibraryCodexController library_codex(
            QString::fromStdString(catalog),
            inference_prefs.runtimeEndpoint()
        );
        QObject::connect(
            &inference_prefs,
            &InferencePreferences::runtimeEndpointChanged,
            &library_codex,
            [&] { library_codex.setRuntimeEndpoint(inference_prefs.runtimeEndpoint()); }
        );
        QObject::connect(
            &ui_prefs,
            &UiPreferences::localSearchAssistChanged,
            &library_assistant,
            [&] { library_assistant.setEnabled(ui_prefs.localSearchAssist()); }
        );
        SelectionTranscriptionController selection_transcription(
            QString::fromStdString(catalog),
            QString::fromStdString(cache_root)
        );
        TranscriptExportController transcript_exporter;
        GeneratedAudioController generated_narration(QString::fromStdString(catalog));
        GeneratedAudioController generated_sound_material(
            QString::fromStdString(catalog),
            nullptr,
            {},
            GeneratedAudioController::Kind::SoundMaterial
        );
        AudioStreamImportController audio_stream_import(
            QFileInfo(QString::fromStdString(catalog)).absolutePath()
        );
        SemanticSearchController material_search(
            QString::fromStdString(catalog),
            inference_prefs.runtimeEndpoint()
        );
        QObject::connect(
            &inference_prefs,
            &InferencePreferences::runtimeEndpointChanged,
            &material_search,
            [&] { material_search.setRuntimeEndpoint(inference_prefs.runtimeEndpoint()); }
        );
        SpectrogramPreviewController spectrogram_preview;
        NoiseProfileController noise_profile;
        ClickAnalysisController click_analysis;
        QObject::connect(
            &inference_prefs,
            &InferencePreferences::runtimeEndpointChanged,
            &semantic_search,
            [&inference_prefs, &semantic_search, &library_lookup, &library_assistant] {
                semantic_search.setRuntimeEndpoint(inference_prefs.runtimeEndpoint());
                library_lookup.setRuntimeEndpoint(inference_prefs.runtimeEndpoint());
                library_assistant.setRuntimeEndpoint(inference_prefs.runtimeEndpoint());
            }
        );
        if (!independent_editor.independent())
            backend.startWorkers(inference_prefs.runtimeEndpoint());

        QQmlApplicationEngine engine;
        // Qt 6.11's default import paths start at qrc:/qt/qml, while Echo's
        // executable module keeps its generated qmldir at qrc:/EchoDesktop.
        engine.addImportPath(QStringLiteral("qrc:/"));
        engine.rootContext()->setContextProperty(
            QStringLiteral("audioStreamImport"),
            &audio_stream_import
        );
        engine.rootContext()->setContextProperty(QStringLiteral("backend"), &backend);
        engine.rootContext()->setContextProperty(QStringLiteral("waveLibrary"), &wave_library);
        engine.rootContext()->setContextProperty(QStringLiteral("waveApp"), &wave_app);
        engine.rootContext()->setContextProperty(QStringLiteral("waveListening"), &wave_listening);
        engine.rootContext()->setContextProperty(
            QStringLiteral("waveCollection"),
            &wave_collection
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("transcriptExporter"),
            &transcript_exporter
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("assemblyHistoryController"),
            &assembly_history
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("assemblyHistoryPlayer"),
            &assembly_history_player
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("generatedSoundMaterial"),
            &generated_sound_material
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("generatedNarration"),
            &generated_narration
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("selectionTranscription"),
            &selection_transcription
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("materialSearch"),
            &material_search
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("independentEditor"),
            &independent_editor
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("assemblyWaveforms"),
            &assembly_waveforms
        );
        engine.rootContext()->setContextProperty(QStringLiteral("player"), &player);
        engine.rootContext()->setContextProperty(QStringLiteral("noiseProfile"), &noise_profile);
        engine.rootContext()->setContextProperty(QStringLiteral("clickAnalysis"), &click_analysis);
        engine.rootContext()->setContextProperty(
            QStringLiteral("materialPlayer"),
            &material_player
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("soundAssemblyController"),
            &sound_assembly
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("loudnessAnalyzer"),
            &loudness_analyzer
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("renderExporter"),
            &render_exporter
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("renderedSpectralWorkingCopy"),
            &rendered_spectral_working_copy
        );
        engine.rootContext()->setContextProperty(QStringLiteral("batchExporter"), &batch_exporter);
        engine.rootContext()->setContextProperty(
            QStringLiteral("impulseResponseController"),
            &impulse_response_controller
        );
        engine.rootContext()->setContextProperty(QStringLiteral("uiPrefs"), &ui_prefs);
        engine.rootContext()->setContextProperty(
            QStringLiteral("creativeVfxPresets"),
            &creative_vfx_presets
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("inferencePrefs"),
            &inference_prefs
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("semanticSearch"),
            &semantic_search
        );
        engine.rootContext()->setContextProperty(QStringLiteral("libraryLookup"), &library_lookup);
        engine.rootContext()->setContextProperty(
            QStringLiteral("passageLibrary"),
            &passage_library
        );
        engine.rootContext()->setContextProperty(QStringLiteral("libraryCodex"), &library_codex);
        engine.rootContext()->setContextProperty(
            QStringLiteral("libraryAssistant"),
            &library_assistant
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("spectrogramPreview"),
            &spectrogram_preview
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("memorySmokeMaterial"),
            qEnvironmentVariable("ECHO_DEBUG_MEMORY_MATERIAL")
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("multitrackSmokeRoot"),
            qEnvironmentVariable("ECHO_DEBUG_MULTITRACK_ROOT")
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("complexSmokeEnabled"),
            qEnvironmentVariableIsSet("ECHO_DEBUG_COMPLEX")
        );
        ui_prefs.attachEngine(engine);
        engine.rootContext()->setContextProperty(
            QStringLiteral("spectralSmokeRoot"),
            qEnvironmentVariable("ECHO_DEBUG_SPECTRAL_ROOT")
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("noiseSmokeRoot"),
            qEnvironmentVariable("ECHO_DEBUG_NOISE_ROOT")
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("independentSmokeRoot"),
            qEnvironmentVariable("ECHO_DEBUG_INDEPENDENT_ROOT")
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("independentSmokeReopen"),
            qEnvironmentVariableIsSet("ECHO_DEBUG_INDEPENDENT_REOPEN")
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("independentHandoffValidation"),
            qEnvironmentVariableIsSet("ECHO_DEBUG_TOOL_HANDOFF")
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("independentAiValidation"),
            qEnvironmentVariableIsSet("ECHO_DEBUG_EDITOR_AI")
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("independentClickValidation"),
            qEnvironmentVariableIsSet("ECHO_DEBUG_CLICK_REPAIR")
        );
        engine.rootContext()->setContextProperty(
            QStringLiteral("independentDisclosureValidation"),
            qEnvironmentVariableIsSet("ECHO_DEBUG_SOURCE_DISCLOSURE")
        );
        engine.loadFromModule(
            "EchoDesktop",
            independent_editor.independent() ? "IndependentEditor" : "Main"
        );
        if (!engine.rootObjects().isEmpty() && independent_editor.independent()
            && !independent_editor.initialFiles().isEmpty()) {
            QList<QUrl> inputs;
            for (const auto& path : independent_editor.initialFiles())
                inputs.append(QUrl::fromLocalFile(path));
            auto* shell = engine.rootObjects().first();
            QTimer::singleShot(0, shell, [shell, inputs] {
                QMetaObject::invokeMethod(
                    shell,
                    "importAudioFiles",
                    Q_ARG(QVariant, QVariant::fromValue(inputs))
                );
            });
        }
        if (engine.rootObjects().isEmpty()) {
            std::cerr << "Echo QML shell failed to load" << std::endl;
            return 1;
        }
#if defined(Q_OS_MACOS)
        QObject* const root_object = engine.rootObjects().first();
        QObject* const title_toolbar =
            root_object->findChild<QObject*>(QStringLiteral("titleToolBar"));
        const int title_bar_height =
            title_toolbar == nullptr ? 48 : qRound(title_toolbar->property("height").toReal());
        installMacTitleBarAlignment(qobject_cast<QQuickWindow*>(root_object), title_bar_height);
#endif
        // Optional fixture-driven independent editor workflow.
        if (independent_editor.independent()
            && qEnvironmentVariableIsSet("ECHO_DEBUG_INDEPENDENT_REPORT")
            && !engine.rootObjects().isEmpty()) {
            const QString reportPath = qEnvironmentVariable("ECHO_DEBUG_INDEPENDENT_REPORT");
            QObject* root = engine.rootObjects().first();
            auto* timer = new QTimer(root);
            timer->setInterval(200);
            QObject::connect(timer, &QTimer::timeout, root, [root, reportPath] {
                const int stage = root->property("independentSmokeStage").toInt();
                if ((stage == 3 || stage == 6)
                    && !QFile::exists(reportPath + QStringLiteral(".%1.png").arg(stage))) {
                    if (auto* window = qobject_cast<QQuickWindow*>(root))
                        window->grabWindow().save(
                            reportPath + QStringLiteral(".%1.png").arg(stage)
                        );
                }
                const QByteArray report =
                    root->property("independentSmokeReport").toString().toUtf8();
                if (report.isEmpty())
                    return;
                QJsonObject object = QJsonDocument::fromJson(report).object();
                object.insert(QStringLiteral("workspace"), QDir::currentPath());
                QFile file(reportPath);
                if (file.open(QIODevice::WriteOnly))
                    file.write(QJsonDocument(object).toJson());
                if (auto* window = qobject_cast<QQuickWindow*>(root))
                    window->grabWindow().save(reportPath + QStringLiteral(".png"));
                QGuiApplication::exit(object.value(QStringLiteral("ok")).toBool() ? 0 : 2);
            });
            timer->start();
        }
        // Library workflows use real catalog/render readiness from QML.
        const bool noise_smoke = !qEnvironmentVariable("ECHO_DEBUG_NOISE_REPORT").isEmpty();
        const bool spectral_smoke = !qEnvironmentVariable("ECHO_DEBUG_SPECTRAL_REPORT").isEmpty();
        const bool multitrack_smoke =
            !qEnvironmentVariable("ECHO_DEBUG_MULTITRACK_REPORT").isEmpty();
        if (const auto report_path = qEnvironmentVariable(
                noise_smoke        ? "ECHO_DEBUG_NOISE_REPORT"
                : spectral_smoke   ? "ECHO_DEBUG_SPECTRAL_REPORT"
                : multitrack_smoke ? "ECHO_DEBUG_MULTITRACK_REPORT"
                                   : "ECHO_DEBUG_MEMORY_REPORT"
            );
            !report_path.isEmpty()) {
            auto* root = engine.rootObjects().first();
            auto* timer = new QTimer(root);
            timer->setInterval(150);
            QObject::connect(
                timer,
                &QTimer::timeout,
                root,
                [root,
                 report_path,
                 multitrack_smoke,
                 spectral_smoke,
                 noise_smoke,
                 last_stage = -1]() mutable {
                    const int stage = root->property(
                                              noise_smoke        ? "noiseSmokeStage"
                                              : spectral_smoke   ? "spectralSmokeStage"
                                              : multitrack_smoke ? "multitrackSmokeStage"
                                                                 : "memorySmokeStage"
                    )
                                          .toInt();
                    if (stage != last_stage) {
                        if (auto* window = qobject_cast<QQuickWindow*>(root))
                            window->grabWindow().save(
                                report_path + QStringLiteral(".%1.png").arg(stage)
                            );
                        last_stage = stage;
                    }
                    const auto report = root->property(
                                                noise_smoke        ? "noiseSmokeReport"
                                                : spectral_smoke   ? "spectralSmokeReport"
                                                : multitrack_smoke ? "multitrackSmokeReport"
                                                                   : "memorySmokeReport"
                    )
                                            .toString()
                                            .toUtf8();
                    if (report.isEmpty())
                        return;
                    if (spectral_smoke || noise_smoke) {
                        if (auto* window = qobject_cast<QQuickWindow*>(root))
                            window->grabWindow().save(
                                report_path + QStringLiteral(".complete.png")
                            );
                    }
                    QFile file(report_path);
                    const bool written =
                        file.open(QIODevice::WriteOnly) && file.write(report) == report.size();
                    const bool passed = QJsonDocument::fromJson(report)
                                            .object()
                                            .value(QStringLiteral("ok"))
                                            .toBool();
                    QGuiApplication::exit(written && passed ? 0 : 1);
                }
            );
            timer->start();
            QTimer::singleShot(90'000, &application, [] { QGuiApplication::exit(2); });
        }
        // Isolated Library exchange fixture: exercise the normal QML selection
        // route, native Wave launcher and explicit collection queue.
        const QString waveSmokeExport = qEnvironmentVariable("ECHO_DEBUG_WAVE_COLLECTION");
        const QString waveSmokeReport = qEnvironmentVariable("ECHO_DEBUG_WAVE_COLLECTION_REPORT");
        const QString waveSmokeCopy = qEnvironmentVariable("ECHO_DEBUG_WAVE_COLLECTION_COPY");
        if (!independent_editor.independent() && argc > 2 && !waveSmokeExport.isEmpty()
            && !waveSmokeReport.isEmpty()) {
            auto* shell = engine.rootObjects().first();
            auto* poll = new QTimer(shell);
            poll->setInterval(250);
            QObject::connect(
                poll,
                &QTimer::timeout,
                shell,
                [&wave_library,
                 &wave_collection,
                 &application,
                 poll,
                 waveSmokeExport,
                 waveSmokeReport,
                 waveSmokeCopy,
                 shell,
                 stage = waveSmokeCopy.isEmpty() ? 0 : 1,
                 ticks = 0,
                 launchNotice = QString()]() mutable {
                    if (++ticks > 120) {
                        application.exit(2);
                        return;
                    }
                    if (stage == 0) {
                        QMetaObject::invokeMethod(shell, "openSelectedInWave");
                        stage = 1;
                        return;
                    }
                    if (stage == 1 && !wave_library.busy()) {
                        launchNotice = wave_library.notice();
                        wave_collection.collect(
                            {QUrl::fromLocalFile(waveSmokeExport)},
                            true,
                            {},
                            waveSmokeCopy
                        );
                        stage = 2;
                    }
                    if (stage == 2 && !wave_collection.busy()) {
                        QFile report(waveSmokeReport);
                        const auto output = QJsonDocument(
                                                QJsonObject{
                                                    {"launch_notice", launchNotice},
                                                    {"collection_notice", wave_collection.notice()}
                                                }
                        ).toJson();
                        if (!report.open(QIODevice::WriteOnly)
                            || report.write(output) != output.size()) {
                            application.exit(1);
                            return;
                        }
                        poll->stop();
                        // Let the normal background intake worker process the job.
                        QTimer::singleShot(7000, &application, [&application] {
                            application.exit(0);
                        });
                    }
                }
            );
            poll->start();
        }
        const QString waveProjectSmoke = qEnvironmentVariable("ECHO_DEBUG_WAVE_LISTENING_PROJECT");
        const QString waveProjectReport = qEnvironmentVariable("ECHO_DEBUG_WAVE_LISTENING_REPORT");
        if (!independent_editor.independent() && argc > 2 && !waveProjectSmoke.isEmpty()
            && !waveProjectReport.isEmpty()) {
            const auto source = qEnvironmentVariable("ECHO_DEBUG_WAVE_LISTENING_SOURCE");
            const auto copy = qEnvironmentVariable("ECHO_DEBUG_WAVE_LISTENING_COPY");
            const bool memory = !qEnvironmentVariableIsSet("ECHO_DEBUG_WAVE_LISTENING_MATERIAL");
            const bool keep = qEnvironmentVariable("ECHO_DEBUG_WAVE_LISTENING_MODE") != "audio";
            QObject::connect(
                &wave_listening,
                &WaveListeningController::stateChanged,
                &application,
                [&wave_listening, &backend, waveProjectReport, pending = QVariantList{}]() mutable {
                    if (wave_listening.busy()) {
                        pending = wave_listening.projects();
                        return;
                    }
                    QFile report(waveProjectReport);
                    const auto bytes =
                        QJsonDocument(
                            QJsonObject{
                                {"pending", QJsonArray::fromVariantList(pending)},
                                {"projects",
                                 QJsonArray::fromVariantList(wave_listening.projects())},
                                {"assets", QJsonArray::fromVariantList(backend.listAssets())}
                            }
                        ).toJson();
                    const bool written =
                        report.open(QIODevice::WriteOnly) && report.write(bytes) == bytes.size();
                    QGuiApplication::exit(written && !pending.isEmpty() ? 0 : 1);
                }
            );
            QTimer::singleShot(
                400,
                &application,
                [&wave_listening, waveProjectSmoke, source, copy, memory, keep] {
                    QVariantList sources;
                    if (!source.isEmpty())
                        sources.append(
                            QVariantMap{{"kind", "recording"}, {"id", source}, {"revision", 0}}
                        );
                    wave_listening
                        .render(QUrl::fromLocalFile(waveProjectSmoke), memory, keep, sources, copy);
                }
            );
            QTimer::singleShot(90'000, &application, [] { QGuiApplication::exit(2); });
        }
        const QString listeningReport = qEnvironmentVariable("ECHO_DEBUG_LISTENING_REPORT");
        if (!independent_editor.independent() && argc > 2 && !listeningReport.isEmpty()) {
            auto* shell = engine.rootObjects().first();
            auto* poll = new QTimer(shell);
            poll->setInterval(150);
            QObject::connect(
                poll,
                &QTimer::timeout,
                shell,
                [shell, poll, listeningReport, &player, started = false, ticks = 0]() mutable {
                    auto* session =
                        shell->findChild<QObject*>(QStringLiteral("libraryListeningSession"));
                    if (!started && session) {
                        if (auto* button =
                                shell->findChild<QObject*>(QStringLiteral("enterListeningMode"))) {
                            QMetaObject::invokeMethod(button, "click");
                            player.setVolume(0);
                            session->setProperty("gapMillis", 0);
                            started = QMetaObject::invokeMethod(session, "start");
                        }
                    }
                    const QString phase =
                        session ? session->property("phase").toString() : QString();
                    if (phase != "ended" && phase != "unavailable" && ++ticks < 200)
                        return;
                    poll->stop();
                    const auto bytes =
                        QJsonDocument(
                            QJsonObject{
                                {"phase", phase},
                                {"skipped",
                                 session ? session->property("skippedCount").toInt() : 0},
                                {"last_index", session ? session->property("index").toInt() : -1},
                                {"error", player.errorText()}
                            }
                        ).toJson();
                    QFile report(listeningReport);
                    const bool written =
                        report.open(QIODevice::WriteOnly) && report.write(bytes) == bytes.size();
                    QGuiApplication::exit(written && phase == "ended" ? 0 : 1);
                }
            );
            poll->start();
        }
        // Headless smoke aids: ECHO_DEBUG_SCREENSHOT=/path.png captures the
        // first window after the shell settles; ECHO_DEBUG_AUTOPLAY=/file.wav
        // plays a recording first (used together for automated playback
        // smoke). Both are dev-only.
        if (const char* autoplay = std::getenv("ECHO_DEBUG_AUTOPLAY")) {
            const QString autoplay_path = QString::fromUtf8(autoplay);
            QTimer::singleShot(500, &player, [&player, autoplay_path] {
                qInfo("autoplay: %s", qPrintable(autoplay_path));
                player.play(autoplay_path);
            });
        }
        if (std::getenv("ECHO_DEBUG_OPEN_SETTINGS") != nullptr) {
            QObject* root = engine.rootObjects().first();
            const QStringList panes{"general", "listening", "library", "wave", "analysis"};
            const auto pane = panes.indexOf(qEnvironmentVariable("ECHO_DEBUG_OPEN_SETTINGS"));
            QTimer::singleShot(250, root, [root, pane] {
                if (pane >= 0)
                    QMetaObject::invokeMethod(
                        root,
                        "debugOpenSettingsSection",
                        Q_ARG(int, static_cast<int>(pane))
                    );
                else
                    QMetaObject::invokeMethod(root, "openSettings");
            });
        }
        if (!independent_editor.independent() && argc > 2) {
            auto* root = engine.rootObjects().first();
            const auto files = QJsonDocument::fromJson(qgetenv("ECHO_DEBUG_IMPORT_FILES")).array();
            if (!files.isEmpty()) {
                QVariantList urls;
                for (const auto& file : files)
                    urls.append(QUrl::fromLocalFile(file.toString()));
                QTimer::singleShot(350, root, [root, urls] {
                    QMetaObject::invokeMethod(
                        root,
                        "debugReviewImport",
                        Q_ARG(QVariant, QVariant(urls)),
                        Q_ARG(bool, qEnvironmentVariableIsSet("ECHO_DEBUG_IMPORT_SUBMIT"))
                    );
                });
            }
            const auto versions = qEnvironmentVariable("ECHO_DEBUG_LISTENING_VERSIONS");
            if (!versions.isEmpty()) {
                QTimer::singleShot(350, root, [root, versions] {
                    QMetaObject::invokeMethod(
                        root,
                        "debugListeningVersions",
                        Q_ARG(QString, versions)
                    );
                });
            }
        }
        if (std::getenv("ECHO_DEBUG_OPEN_LIBRARY") != nullptr) {
            QObject* root = engine.rootObjects().first();
            QTimer::singleShot(250, root, [root] {
                QMetaObject::invokeMethod(root, "openLibrary");
            });
        }
        if (std::getenv("ECHO_DEBUG_OPEN_ALBUM") != nullptr) {
            QObject* root = engine.rootObjects().first();
            QTimer::singleShot(750, root, [root] {
                QMetaObject::invokeMethod(root, "debugOpenAlbumDialog");
            });
        }
        if (const char* album_name = std::getenv("ECHO_DEBUG_CREATE_ALBUM")) {
            QObject* root = engine.rootObjects().first();
            const QString name = QString::fromUtf8(album_name);
            QTimer::singleShot(900, root, [root, name] {
                QMetaObject::invokeMethod(root, "debugCreateAlbum", Q_ARG(QString, name));
            });
        }
        if (const char* search_text = std::getenv("ECHO_DEBUG_SEARCH")) {
            QObject* root = engine.rootObjects().first();
            const QString query = QString::fromUtf8(search_text);
            const bool show_assistant = std::getenv("ECHO_DEBUG_SHOW_SEARCH_ASSISTANT") != nullptr;
            QTimer::singleShot(600, root, [root, query, show_assistant] {
                QMetaObject::invokeMethod(
                    root,
                    "debugSearch",
                    Q_ARG(QString, query),
                    Q_ARG(bool, show_assistant)
                );
            });
        }
        if (const char* codex_prompt = std::getenv("ECHO_DEBUG_CODEX")) {
            QObject* root = engine.rootObjects().first();
            const QString prompt = QString::fromUtf8(codex_prompt);
            QTimer::singleShot(650, root, [root, prompt, &library_codex] {
                QMetaObject::invokeMethod(root, "debugOpenCodex");
                if (!prompt.isEmpty()) {
                    QObject::connect(
                        &library_codex,
                        &LibraryCodexController::changed,
                        root,
                        [&library_codex, prompt, sent = false]() mutable {
                            if (!sent && library_codex.allowed() && !library_codex.busy()
                                && !library_codex.models().isEmpty()) {
                                sent = true;
                                library_codex.send(prompt);
                            }
                        }
                    );
                }
            });
        }
        if (std::getenv("ECHO_DEBUG_OPEN_TAPE") != nullptr) {
            QObject* root = engine.rootObjects().first();
            QTimer::singleShot(750, root, [root] {
                QMetaObject::invokeMethod(root, "debugOpenSoundTape");
            });
        }
        if (std::getenv("ECHO_DEBUG_PLAY_TAPE") != nullptr) {
            QObject* root = engine.rootObjects().first();
            QTimer::singleShot(1'200, root, [root] {
                QMetaObject::invokeMethod(root, "debugPlaySoundTape");
            });
        }
        if (const auto path = qEnvironmentVariable("ECHO_DEBUG_SPECTRAL_SOURCE"); !path.isEmpty()) {
            auto* root = engine.rootObjects().first();
            QTimer::singleShot(750, root, [root, path] {
                QMetaObject::invokeMethod(root, "debugOpenSpectralSource", Q_ARG(QString, path));
            });
        }
        if (std::getenv("ECHO_DEBUG_OPEN_EDITOR") != nullptr) {
            QObject* root = engine.rootObjects().first();
            QTimer::singleShot(750, root, [root] {
                QMetaObject::invokeMethod(root, "showSoundEditor");
            });
        }
        if (std::getenv("ECHO_DEBUG_OPEN_ASSEMBLY") != nullptr) {
            QObject* root = engine.rootObjects().first();
            QTimer::singleShot(750, root, [root] {
                QMetaObject::invokeMethod(root, "showSoundAssembly");
            });
        }
        if (std::getenv("ECHO_DEBUG_CREATE_ASSEMBLY") != nullptr) {
            QObject* root = engine.rootObjects().first();
            QTimer::singleShot(900, root, [root] {
                QMetaObject::invokeMethod(root, "debugCreateSoundAssembly");
            });
        }
        if (const char* assembly_export_path = std::getenv("ECHO_DEBUG_ASSEMBLY_EXPORT")) {
            QObject* root = engine.rootObjects().first();
            const QUrl destination = QUrl::fromLocalFile(QString::fromUtf8(assembly_export_path));
            QObject::connect(
                &sound_assembly,
                &SoundAssemblyController::stateChanged,
                &application,
                [&sound_assembly] {
                    if (!sound_assembly.running()
                        && (sound_assembly.hasResult() || !sound_assembly.errorText().isEmpty())) {
                        QGuiApplication::exit(sound_assembly.hasResult() ? 0 : 1);
                    }
                }
            );
            QTimer::singleShot(1'200, root, [root, destination] {
                QMetaObject::invokeMethod(
                    root,
                    "debugExportSoundAssembly",
                    Q_ARG(QUrl, destination)
                );
            });
            QTimer::singleShot(120'000, &application, [] { QGuiApplication::exit(2); });
        }
        if (std::getenv("ECHO_DEBUG_REPLAY_EDITOR") != nullptr) {
            QObject* root = engine.rootObjects().first();
            QTimer::singleShot(750, root, [root] {
                QMetaObject::invokeMethod(root, "debugReplaySoundEditor");
            });
        }
        if (std::getenv("ECHO_DEBUG_OPEN_EXPORT") != nullptr) {
            QObject* root = engine.rootObjects().first();
            QTimer::singleShot(900, root, [root] {
                QMetaObject::invokeMethod(root, "debugOpenExportDialog");
            });
        }
        if (std::getenv("ECHO_DEBUG_OPEN_BATCH_EXPORT") != nullptr) {
            QObject* root = engine.rootObjects().first();
            QTimer::singleShot(900, root, [root] {
                QMetaObject::invokeMethod(root, "debugOpenBatchDialog");
            });
        }
        if (const char* batch_directory = std::getenv("ECHO_DEBUG_BATCH_EXPORT")) {
            QObject* root = engine.rootObjects().first();
            const QUrl destination = QUrl::fromLocalFile(QString::fromUtf8(batch_directory));
            const QString format = QString::fromUtf8(
                std::getenv("ECHO_DEBUG_BATCH_FORMAT") == nullptr
                    ? "wav_pcm24"
                    : std::getenv("ECHO_DEBUG_BATCH_FORMAT")
            );
            QObject::connect(
                &batch_exporter,
                &BatchExportController::stateChanged,
                &application,
                [&batch_exporter] {
                    if (!batch_exporter.running() && batch_exporter.hasResult()) {
                        QGuiApplication::exit(batch_exporter.failedCount() == 0 ? 0 : 1);
                    }
                }
            );
            QTimer::singleShot(900, root, [root, destination, format] {
                QMetaObject::invokeMethod(
                    root,
                    "debugBatchExport",
                    Q_ARG(QUrl, destination),
                    Q_ARG(QString, format)
                );
            });
            QTimer::singleShot(120'000, &application, [] { QGuiApplication::exit(2); });
        }
        if (std::getenv("ECHO_DEBUG_RESUME_BATCH_EXPORT") != nullptr) {
            QObject::connect(
                &batch_exporter,
                &BatchExportController::stateChanged,
                &application,
                [&batch_exporter] {
                    if (!batch_exporter.running() && batch_exporter.hasResult()) {
                        QGuiApplication::exit(batch_exporter.failedCount() == 0 ? 0 : 1);
                    }
                }
            );
            QTimer::singleShot(900, &batch_exporter, [&batch_exporter] {
                batch_exporter.resume();
            });
            QTimer::singleShot(120'000, &application, [] { QGuiApplication::exit(2); });
        }
        if (const char* export_path = std::getenv("ECHO_DEBUG_EXPORT")) {
            QObject* root = engine.rootObjects().first();
            const QUrl destination = QUrl::fromLocalFile(QString::fromUtf8(export_path));
            QObject::connect(
                &render_exporter,
                &RenderExportController::stateChanged,
                &application,
                [&render_exporter] {
                    if (!render_exporter.running()
                        && (render_exporter.hasResult()
                            || !render_exporter.errorText().isEmpty())) {
                        QGuiApplication::exit(render_exporter.hasResult() ? 0 : 1);
                    }
                }
            );
            QTimer::singleShot(900, root, [root, destination] {
                QMetaObject::invokeMethod(root, "debugExportSound", Q_ARG(QUrl, destination));
            });
            QTimer::singleShot(30'000, &application, [] { QGuiApplication::exit(2); });
        }
        if (const char* shot = std::getenv("ECHO_DEBUG_SCREENSHOT")) {
            if (auto* window = qobject_cast<QQuickWindow*>(engine.rootObjects().first())) {
                const bool replay_editor = std::getenv("ECHO_DEBUG_REPLAY_EDITOR") != nullptr;
                const bool delayed = std::getenv("ECHO_DEBUG_AUTOPLAY") != nullptr
                                     || std::getenv("ECHO_DEBUG_OPEN_SETTINGS") != nullptr
                                     || std::getenv("ECHO_DEBUG_IMPORT_FILES") != nullptr
                                     || std::getenv("ECHO_DEBUG_LISTENING_VERSIONS") != nullptr
                                     || std::getenv("ECHO_DEBUG_OPEN_LIBRARY") != nullptr
                                     || std::getenv("ECHO_DEBUG_OPEN_ALBUM") != nullptr
                                     || std::getenv("ECHO_DEBUG_CREATE_ALBUM") != nullptr
                                     || std::getenv("ECHO_DEBUG_SEARCH") != nullptr
                                     || std::getenv("ECHO_DEBUG_OPEN_TAPE") != nullptr
                                     || std::getenv("ECHO_DEBUG_PLAY_TAPE") != nullptr
                                     || std::getenv("ECHO_DEBUG_OPEN_EDITOR") != nullptr
                                     || std::getenv("ECHO_DEBUG_SPECTRAL_SOURCE") != nullptr
                                     || std::getenv("ECHO_DEBUG_OPEN_ASSEMBLY") != nullptr
                                     || std::getenv("ECHO_DEBUG_CREATE_ASSEMBLY") != nullptr
                                     || std::getenv("ECHO_DEBUG_OPEN_EXPORT") != nullptr
                                     || std::getenv("ECHO_DEBUG_OPEN_BATCH_EXPORT") != nullptr
                                     || replay_editor;
                const bool semantic_search = std::getenv("ECHO_DEBUG_SEARCH") != nullptr;
                const bool assistant_search =
                    std::getenv("ECHO_DEBUG_SHOW_SEARCH_ASSISTANT") != nullptr
                    && ui_prefs.localSearchAssist();
                const bool codex_visible = std::getenv("ECHO_DEBUG_CODEX") != nullptr;
                const int delay = codex_visible      ? 28'000
                                  : replay_editor    ? 5000
                                  : assistant_search ? 15'000
                                  : semantic_search  ? 6000
                                  : delayed          ? 3000
                                                     : 800;
                QTimer::singleShot(delay, window, [window, shot] {
                    window->grabWindow().save(QString::fromUtf8(shot));
                    QGuiApplication::exit(0);
                });
            }
        }
        return QGuiApplication::exec();
    } catch (const rust::Error& error) {
        std::cerr << "cannot open catalog " << catalog << ": " << error.what() << std::endl;
        return 1;
    }
}
