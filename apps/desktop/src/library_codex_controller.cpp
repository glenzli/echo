#include "library_codex_controller.hpp"

#include <QDir>
#include <QFutureWatcher>
#include <QJsonDocument>
#include <QStandardPaths>
#include <QtConcurrent/QtConcurrentRun>

#include <utility>
#include <vector>

#include "echo-desktop-bridge/src/lib.rs.h"
#include "rust/cxx.h"

namespace {

QString preferencePath() {
    return QDir(QStandardPaths::writableLocation(QStandardPaths::AppConfigLocation))
        .filePath(QStringLiteral("echo.conf"));
}

QByteArray bytes(const rust::String& value) {
    return {value.data(), static_cast<qsizetype>(value.size())};
}

struct Outcome {
    QByteArray output;
    QString error;
};

} // namespace

struct LibraryCodexController::Host {
    explicit Host(const QString& catalog) :
        bridge(echo::desktop::new_library_codex(catalog.toStdString())) {}
    rust::Box<echo::desktop::LibraryCodex> bridge;
};

LibraryCodexController::LibraryCodexController(QString catalog, QString endpoint, QObject* parent) :
    QObject(parent), host_(std::make_shared<Host>(catalog)),
    settings_(preferencePath(), QSettings::IniFormat), endpoint_(std::move(endpoint)) {
    allowed_ = settings_.value(QStringLiteral("codex/allowed"), false).toBool();
    executable_ = settings_.value(QStringLiteral("codex/executable")).toString();
    model_ = settings_.value(QStringLiteral("codex/model")).toString();
    effort_ = settings_.value(QStringLiteral("codex/effort")).toString();
    timer_.setInterval(140);
    connect(&timer_, &QTimer::timeout, this, &LibraryCodexController::poll);
}

LibraryCodexController::~LibraryCodexController() {
    host_->bridge->codex_cancel();
    host_->bridge->codex_disconnect_external();
}

void LibraryCodexController::setAllowed(bool allowed) {
    if (allowed_ == allowed)
        return;
    allowed_ = allowed;
    settings_.setValue(QStringLiteral("codex/allowed"), allowed_);
    if (!allowed_) {
        resetRequest();
        models_.clear();
        messages_.clear();
    }
    refreshScope();
    emit accessChanged();
    emit changed();
    if (allowed_)
        discover();
}

void LibraryCodexController::setExecutable(const QString& value) {
    const auto path = value.trimmed();
    if (busy_ || executable_ == path)
        return;
    executable_ = path;
    settings_.setValue(QStringLiteral("codex/executable"), executable_);
    resetRequest();
    models_.clear();
    messages_.clear();
    emit changed();
    discover();
}

QVariantMap LibraryCodexController::modelEntry(const QString& name) const {
    for (const auto& item : models_) {
        const auto entry = item.toMap();
        if (entry.value(QStringLiteral("id")).toString() == name)
            return entry;
    }
    return {};
}

void LibraryCodexController::setModel(const QString& model) {
    const auto entry = modelEntry(model);
    if (busy_ || model == model_ || entry.isEmpty())
        return;
    model_ = model;
    effort_ = entry.value(QStringLiteral("defaultEffort")).toString();
    settings_.setValue(QStringLiteral("codex/model"), model_);
    settings_.setValue(QStringLiteral("codex/effort"), effort_);
    emit changed();
}

void LibraryCodexController::setEffort(const QString& effort) {
    const auto known = modelEntry(model_).value(QStringLiteral("efforts")).toStringList();
    if (busy_ || effort == effort_ || !known.contains(effort))
        return;
    effort_ = effort;
    settings_.setValue(QStringLiteral("codex/effort"), effort_);
    emit changed();
}

void LibraryCodexController::adoptModels(const QVariantList& models) {
    models_ = models;
    auto entry = modelEntry(model_);
    if (entry.isEmpty()) {
        for (const auto& item : models_) {
            const auto choice = item.toMap();
            if (entry.isEmpty() || choice.value(QStringLiteral("isDefault")).toBool())
                entry = choice;
        }
        model_ = entry.value(QStringLiteral("id")).toString();
    }
    if (!entry.value(QStringLiteral("efforts")).toStringList().contains(effort_))
        effort_ = entry.value(QStringLiteral("defaultEffort")).toString();
}

void LibraryCodexController::setRuntimeEndpoint(const QString& endpoint) {
    if (endpoint_ != endpoint) {
        endpoint_ = endpoint;
        refreshScope();
    }
}

void LibraryCodexController::setScope(
    const QStringList& ids,
    int revision,
    const QString& selected
) {
    if (ids_ == ids && revision_ == revision) {
        setSelected(selected);
        return;
    }
    ids_ = ids;
    revision_ = revision;
    selected_ = selected;
    refreshScope();
}

void LibraryCodexController::setSelected(const QString& selected) {
    if (selected_ == selected)
        return;
    selected_ = selected;
    if (allowed_ || external_connected_)
        host_->bridge->codex_selection(selected_.toStdString());
}

void LibraryCodexController::refreshScope() {
    std::vector<rust::String> ids;
    if (allowed_ || external_connected_) {
        ids.reserve(static_cast<std::size_t>(ids_.size()));
        for (const auto& id : ids_)
            ids.emplace_back(id.toStdString());
    } else {
        ids_.clear();
        selected_.clear();
        revision_ = -1;
    }
    host_->bridge->codex_scope(
        {ids.data(), ids.size()},
        revision_,
        selected_.toStdString(),
        endpoint_.toStdString()
    );
    poll();
}

void LibraryCodexController::setExternalConnected(bool connected) {
    if (external_connected_ == connected)
        return;
    external_error_.clear();
    if (connected) {
        const auto directory = qEnvironmentVariable("CODEX_HOME", QDir::home().filePath(".codex"));
        try {
            host_->bridge->codex_connect_external(
                QDir(directory).filePath("config.toml").toStdString()
            );
            external_connected_ = true;
            timer_.start();
        } catch (const rust::Error& error) {
            external_error_ = QString::fromUtf8(error.what());
        }
    } else {
        host_->bridge->codex_disconnect_external();
        external_connected_ = false;
        if (!busy_)
            timer_.stop();
    }
    refreshScope();
    emit accessChanged();
}

void LibraryCodexController::discover() {
    if (allowed_ && !busy_)
        run({});
}

bool LibraryCodexController::send(const QString& text) {
    const auto input = text.trimmed();
    if (!allowed_ || busy_ || models_.isEmpty() || model_.isEmpty() || effort_.isEmpty()
        || input.isEmpty())
        return false;
    if (input.toUcs4().size() > 600) {
        error_ = QStringLiteral("codex_input_too_long");
        emit changed();
        return false;
    }
    appendMessage(QStringLiteral("user"), input);
    run(input);
    return true;
}

void LibraryCodexController::run(const QString& text) {
    const bool catalog = text.isEmpty();
    busy_ = true;
    status_ = catalog ? QStringLiteral("connecting") : QStringLiteral("running");
    error_.clear();
    activity_.clear();
    last_progress_.clear();
    emit changed();
    auto* watcher = new QFutureWatcher<Outcome>(this);
    connect(
        watcher,
        &QFutureWatcher<Outcome>::finished,
        this,
        [this, watcher, generation = generation_, catalog] {
            const auto result = watcher->result();
            watcher->deleteLater();
            if (generation == generation_) {
                poll();
                error_ = result.error;
                status_ = error_.isEmpty() ? QStringLiteral("ready") : QStringLiteral("error");
                if (error_.isEmpty()) {
                    if (catalog)
                        adoptModels(QJsonDocument::fromJson(result.output).toVariant().toList());
                    else
                        appendMessage(
                            QStringLiteral("assistant"),
                            QString::fromUtf8(result.output)
                        );
                }
            }
            busy_ = false;
            if (!external_connected_)
                timer_.stop();
            emit changed();
        }
    );
    auto host = host_;
    const auto ticket = host->bridge->codex_ticket();
    timer_.start();
    watcher->setFuture(
        QtConcurrent::run(
            [host, ticket, path = executable_, model = model_, effort = effort_, text] {
                try {
                    return Outcome{
                        bytes(host->bridge->codex_run(
                            ticket,
                            path.toStdString(),
                            model.toStdString(),
                            effort.toStdString(),
                            text.toStdString()
                        )),
                        {}
                    };
                } catch (const rust::Error& error) {
                    return Outcome{{}, QString::fromUtf8(error.what())};
                }
            }
        )
    );
}

void LibraryCodexController::resetRequest() {
    ++generation_;
    host_->bridge->codex_cancel();
    error_.clear();
    status_ = models_.isEmpty() ? QString{} : QStringLiteral("ready");
    activity_.clear();
    last_progress_.clear();
}

void LibraryCodexController::stop() {
    resetRequest();
    status_ = QStringLiteral("stopped");
    emit changed();
}

void LibraryCodexController::newConversation() {
    resetRequest();
    messages_.clear();
    emit changed();
}

QVariantMap LibraryCodexController::takeProposal(const QString& id, bool approved) {
    const auto result = bytes(host_->bridge->codex_take_proposal(id.toStdString(), approved));
    poll();
    return QJsonDocument::fromJson(result).toVariant().toMap();
}

void LibraryCodexController::reportProposal(const QString& id, bool applied) {
    host_->bridge->codex_report(id.toStdString(), applied);
    poll();
}

void LibraryCodexController::appendMessage(const QString& role, const QString& text) {
    messages_.append(QVariantMap{{QStringLiteral("role"), role}, {QStringLiteral("text"), text}});
    if (messages_.size() > 32)
        messages_.removeFirst();
}

void LibraryCodexController::poll() {
    const auto view = bytes(host_->bridge->codex_view_since(last_view_version_));
    if (!view.isEmpty()) {
        library_ = QJsonDocument::fromJson(view).toVariant().toMap();
        last_view_version_ = library_.value(QStringLiteral("version")).toULongLong();
        emit libraryChanged();
    }
    if (!busy_ || status_ != QStringLiteral("running"))
        return;
    const auto progress = bytes(host_->bridge->codex_progress());
    if (last_progress_ == progress)
        return;
    last_progress_ = progress;
    activity_ = QJsonDocument::fromJson(progress).toVariant().toList();
    emit changed();
}
