#include "library_search_assistant_controller.hpp"

#include <QFutureWatcher>
#include <QVariantMap>
#include <QtConcurrent/QtConcurrentRun>

#include <utility>
#include <vector>

#include "echo-desktop-bridge/src/lib.rs.h"
#include "rust/cxx.h"

namespace {

QString utf8(const rust::String& value) {
    return QString::fromUtf8(value.data(), static_cast<qsizetype>(value.size()));
}

std::vector<rust::String> rustStrings(const QStringList& strings) {
    std::vector<rust::String> result;
    result.reserve(static_cast<std::size_t>(strings.size()));
    for (const auto& value : strings)
        result.emplace_back(value.toStdString());
    return result;
}

} // namespace

struct LibrarySearchAssistantController::Active {
    explicit Active(quint64 requestGeneration) : generation(requestGeneration) {}
    rust::Box<echo::desktop::LibraryAssistTask> task = echo::desktop::new_library_assist();
    quint64 generation;
};

LibrarySearchAssistantController::LibrarySearchAssistantController(
    QString catalog,
    QString endpoint,
    bool enabled,
    QObject* parent
) :
    QObject(parent), catalog_(std::move(catalog)), endpoint_(std::move(endpoint)),
    enabled_(enabled) {
    debounce_.setSingleShot(true);
    debounce_.setInterval(680);
    poll_.setInterval(160);
    connect(&debounce_, &QTimer::timeout, this, &LibrarySearchAssistantController::start);
    connect(&poll_, &QTimer::timeout, this, &LibrarySearchAssistantController::refreshProgress);
}

LibrarySearchAssistantController::~LibrarySearchAssistantController() {
    if (active_)
        active_->task->cancel();
}

void LibrarySearchAssistantController::consider(
    const QString& query,
    const QStringList& scope,
    const QStringList& seeds,
    int revision,
    bool strong
) {
    const auto normalized = enabled_ && !scope.isEmpty() ? query.simplified() : QString{};
    if (normalized == request_.query
        && (normalized.isEmpty()
            || (request_.scope == scope && request_.revision == revision
                && request_.strong == strong))) {
        if (status_ == QStringLiteral("pending"))
            request_.seeds = seeds;
        return;
    }
    if (normalized.toUcs4().size() > 240) {
        request_ = Request{normalized, scope, seeds, revision, strong};
        reset(QStringLiteral("tooLong"));
        return;
    }
    request_ =
        normalized.isEmpty() ? Request{} : Request{normalized, scope, seeds, revision, strong};
    if (request_.query.isEmpty())
        reset({});
    else if (strong)
        reset(QStringLiteral("direct"));
    else
        reset(QStringLiteral("pending"));
}

void LibrarySearchAssistantController::reset(const QString& status) {
    const bool discard =
        status_ == QStringLiteral("found") || status_ == QStringLiteral("noEvidence");
    ++generation_;
    if (active_)
        active_->task->cancel();
    debounce_.stop();
    status_ = status;
    round_ = 0;
    activity_.clear();
    hits_.clear();
    if (status == QStringLiteral("pending"))
        debounce_.start();
    emit changed();
    if (discard)
        emit resultsChanged();
}

void LibrarySearchAssistantController::start() {
    if (active_ || debounce_.isActive() || status_ != QStringLiteral("pending"))
        return;
    const auto task = std::make_shared<Active>(generation_);
    active_ = task;
    status_ = QStringLiteral("running");
    emit changed();
    auto* watcher = new QFutureWatcher<void>(this);
    connect(watcher, &QFutureWatcher<void>::finished, this, [this, watcher, task] {
        watcher->deleteLater();
        poll_.stop();
        if (task->generation == generation_) {
            refreshProgress();
            const auto snapshot = task->task->snapshot();
            status_ = utf8(snapshot.status);
            for (const auto& hit : snapshot.hits) {
                hits_.append(
                    QVariantMap{
                        {QStringLiteral("id"), utf8(hit.asset_id)},
                        {QStringLiteral("text"), utf8(hit.text)},
                        {QStringLiteral("startMillis"), static_cast<qlonglong>(hit.start_millis)},
                        {QStringLiteral("originalPath"), utf8(hit.original_path)}
                    }
                );
            }
            emit changed();
            emit resultsChanged();
        }
        active_.reset();
        start();
    });
    poll_.start();
    watcher->setFuture(
        QtConcurrent::run([task, catalog = catalog_, endpoint = endpoint_, request = request_] {
            const auto scope = rustStrings(request.scope);
            const auto seeds = rustStrings(request.seeds);
            task->task->run(
                catalog.toStdString(),
                endpoint.toStdString(),
                request.query.toStdString(),
                {scope.data(), scope.size()},
                {seeds.data(), seeds.size()}
            );
        })
    );
}

void LibrarySearchAssistantController::refreshProgress() {
    if (!active_ || active_->generation != generation_)
        return;
    const auto snapshot = active_->task->snapshot();
    if (round_ == snapshot.round)
        return;
    round_ = snapshot.round;
    activity_.clear();
    for (const auto& step : snapshot.activity) {
        QStringList terms;
        for (const auto& term : step.terms)
            terms.append(utf8(term));
        activity_.append(
            QVariantMap{
                {QStringLiteral("terms"), terms},
                {QStringLiteral("checked"), step.checked_passages}
            }
        );
    }
    emit changed();
}

void LibrarySearchAssistantController::stop() {
    if (status_ == QStringLiteral("running") || status_ == QStringLiteral("pending"))
        reset(QStringLiteral("stopped"));
}

void LibrarySearchAssistantController::retry() {
    if (enabled_ && !request_.query.isEmpty() && status_ != QStringLiteral("running")
        && status_ != QStringLiteral("pending"))
        reset(QStringLiteral("pending"));
}

void LibrarySearchAssistantController::setEnabled(bool enabled) {
    if (enabled_ == enabled)
        return;
    enabled_ = enabled;
    if (!enabled) {
        request_ = {};
        reset({});
    }
}

void LibrarySearchAssistantController::setRuntimeEndpoint(const QString& endpoint) {
    if (endpoint_ == endpoint)
        return;
    endpoint_ = endpoint;
    if (!request_.query.isEmpty() && !request_.strong)
        reset(QStringLiteral("pending"));
}
