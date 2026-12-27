//! UI preferences: appearance mode with system-following effective theme.
//! Mirrors Shadow's UiPreferences contract (system / light / dark).

#pragma once

#include <QGuiApplication>
#include <QObject>
#include <QQmlEngine>
#include <QSettings>
#include <QString>
#include <QTranslator>

#include <memory>

class UiPreferences : public QObject {
    Q_OBJECT
    Q_PROPERTY(int mode READ mode WRITE setMode NOTIFY modeChanged)
    Q_PROPERTY(bool dark READ dark NOTIFY darkChanged)
    Q_PROPERTY(
        QString listeningOrder READ listeningOrder WRITE setListeningOrder NOTIFY
            listeningDefaultsChanged
    )
    Q_PROPERTY(
        int listeningGap READ listeningGap WRITE setListeningGap NOTIFY listeningDefaultsChanged
    )
    Q_PROPERTY(
        int playbackVolume READ playbackVolume WRITE setPlaybackVolume NOTIFY playbackVolumeChanged
    )
    Q_PROPERTY(bool scanOnLaunch READ scanOnLaunch WRITE setScanOnLaunch NOTIFY scanOnLaunchChanged)
    Q_PROPERTY(
        bool localSearchAssist READ localSearchAssist WRITE setLocalSearchAssist NOTIFY
            localSearchAssistChanged
    )
    Q_PROPERTY(
        QString languageMode READ languageMode WRITE setLanguageMode NOTIFY languageModeChanged
    )

  public:
    enum class AppearanceMode {
        System = 0,
        Light = 1,
        Dark = 2,
    };
    Q_ENUM(AppearanceMode)

    explicit UiPreferences(QGuiApplication& application, QObject* parent = nullptr);

    int mode() const;
    void setMode(int mode);

    /// Effective dark state: explicit mode, or the platform scheme in System
    /// mode.
    bool dark() const;

    /// UI language: `system`, `zh_CN`, or `en`.
    QString languageMode() const;
    void setLanguageMode(const QString& mode);
    QString listeningOrder() const {
        return listening_order_;
    }
    void setListeningOrder(const QString& order);
    int listeningGap() const {
        return listening_gap_;
    }
    void setListeningGap(int gap);
    int playbackVolume() const {
        return playback_volume_;
    }
    void setPlaybackVolume(int volume);
    bool scanOnLaunch() const {
        return scan_on_launch_;
    }
    void setScanOnLaunch(bool enabled);
    bool localSearchAssist() const {
        return local_search_assist_;
    }
    void setLocalSearchAssist(bool enabled);

    /// Attaches the QML engine for live retranslation.
    void attachEngine(QQmlEngine& engine);

  signals:
    void modeChanged();
    void darkChanged();
    void languageModeChanged();
    void listeningDefaultsChanged();
    void playbackVolumeChanged();
    void scanOnLaunchChanged();
    void localSearchAssistChanged();

  private:
    void refreshEffectiveAppearance();
    void applyLanguage();
    void storeMode();

    QGuiApplication& application_;
    std::unique_ptr<QSettings> settings_;
    QQmlEngine* engine_ = nullptr;
    std::unique_ptr<QTranslator> translator_;
    int mode_ = static_cast<int>(AppearanceMode::System);
    bool effective_dark_ = true;
    QString language_mode_ = QStringLiteral("system");
    QString effective_language_ = QStringLiteral("en");
    QString listening_order_ = QStringLiteral("newest");
    int listening_gap_ = 2000;
    int playback_volume_ = 80;
    bool scan_on_launch_ = true;
    bool local_search_assist_ = false;
};
