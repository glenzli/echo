#include "library_lookup_controller.hpp"

#include <QByteArrayView>
#include <QFutureWatcher>
#include <QVariantMap>
#include <QtConcurrent/QtConcurrentRun>

#include <utility>
#include <vector>

#include "echo-desktop-bridge/src/lib.rs.h"
#include "rust/cxx.h"

namespace {

QString utf8(const rust::String& value) {
    return QString::fromUtf8(value.data(), value.size());
}

std::vector<rust::String> rustStrings(const QStringList& strings) {
    std::vector<rust::String> result;
    result.reserve(static_cast<std::size_t>(strings.size()));
    for (const auto& value : strings)
        result.emplace_back(value.toStdString());
    return result;
}

QStringList keywordLabels(const rust::Vec<rust::String>& keywords) {
    QStringList labels;
    labels.reserve(static_cast<qsizetype>(keywords.size()));
    for (const auto& keyword : keywords)
        labels.append(utf8(keyword));
    return labels;
}

QVariant readSearchRecords(const QString& catalog) {
    try {
        const auto records =
            echo::desktop::memory_search_records_for_catalog(catalog.toStdString());
        QVariantList rows;
        rows.reserve(static_cast<qsizetype>(records.size()));
        for (const auto& record : records) {
            rows.append(
                QVariantMap{
                    {QStringLiteral("id"), utf8(record.id)},
                    {QStringLiteral("path"), utf8(record.path)},
                    {QStringLiteral("displayPath"), utf8(record.display_path)},
                    {QStringLiteral("pathStatus"), utf8(record.path_status)},
                    {QStringLiteral("durationMillis"),
                     static_cast<qlonglong>(record.duration_millis)},
                    {QStringLiteral("recordedAtMillis"),
                     static_cast<qlonglong>(record.recorded_at_millis)},
                    {QStringLiteral("importedAtMillis"),
                     static_cast<qlonglong>(record.imported_at_millis)},
                    {QStringLiteral("lastListenedAtMillis"),
                     static_cast<qlonglong>(record.last_listened_at_millis)},
                    {QStringLiteral("liked"), record.liked},
                    {QStringLiteral("rating"), static_cast<int>(record.rating)},
                    {QStringLiteral("isAssembly"), record.is_assembly},
                    {QStringLiteral("soundCaption"), utf8(record.sound_caption)},
                    {QStringLiteral("summary"), utf8(record.summary)},
                    {QStringLiteral("eventType"), utf8(record.event_type)},
                    {QStringLiteral("mood"), utf8(record.mood)},
                    {QStringLiteral("keywords"), keywordLabels(record.keywords)},
                    {QStringLiteral("textPreview"), utf8(record.text_preview)},
                    {QStringLiteral("language"), utf8(record.language)},
                    {QStringLiteral("sourceTitle"), utf8(record.source_title)},
                    {QStringLiteral("sourceLocation"), utf8(record.source_location)},
                    {QStringLiteral("analysisState"), utf8(record.analysis_state)},
                    {QStringLiteral("analysisRecovery"), utf8(record.analysis_recovery)},
                }
            );
        }
        return rows;
    } catch (const rust::Error&) {
        qWarning("cannot prepare memory search records");
        return {};
    }
}

struct LookupOutcome {
    QVariantList rows;
    bool ok = false;
};

struct ExpansionOutcome {
    QStringList terms;
    QString status;
};

LookupOutcome searchCatalog(
    const QString& catalog,
    const QString& query,
    const QStringList& terms,
    const QStringList& ids,
    bool wholeMemory
) {
    LookupOutcome result;
    try {
        const auto expansions = rustStrings(terms);
        const auto eligible = rustStrings(ids);
        const auto catalog_path = catalog.toStdString();
        const auto text = query.toStdString();
        const rust::Slice<const rust::String> expansion_slice(expansions.data(), expansions.size());
        const auto hits =
            wholeMemory
                ? echo::desktop::library_memory_text_matches(catalog_path, text, expansion_slice)
                : echo::desktop::library_text_matches(
                      catalog_path,
                      text,
                      expansion_slice,
                      {eligible.data(), eligible.size()}
                  );
        for (const auto& hit : hits) {
            result.rows.append(
                QVariantMap{
                    {QStringLiteral("id"), utf8(hit.asset_id)},
                    {QStringLiteral("path"), utf8(hit.path)},
                    {QStringLiteral("snippet"), utf8(hit.snippet)},
                    {QStringLiteral("evidence"), utf8(hit.evidence)},
                    {QStringLiteral("quality"), static_cast<int>(hit.quality)},
                    {QStringLiteral("expanded"), hit.expanded},
                    {QStringLiteral("matchQuery"), utf8(hit.match_query)}
                }
            );
        }
        result.ok = true;
    } catch (const rust::Error&) {
        // Query text and SQLite diagnostics stay out of application logs.
    }
    return result;
}

QVariantList findPassages(const QString& catalog, const QString& asset, const QString& query) {
    QVariantList result;
    try {
        const auto passages = echo::desktop::library_search_passages(
            catalog.toStdString(),
            asset.toStdString(),
            query.toStdString()
        );
        for (const auto& passage : passages) {
            result.append(
                QVariantMap{
                    {QStringLiteral("text"), utf8(passage.text)},
                    {QStringLiteral("startMillis"), static_cast<qlonglong>(passage.start_millis)},
                    {QStringLiteral("originalPath"), utf8(passage.original_path)}
                }
            );
        }
    } catch (const rust::Error&) {}
    return result;
}

ExpansionOutcome expandQuery(const QString& endpoint, const QString& query) {
    ExpansionOutcome result;
    try {
        for (const auto& term :
             echo::desktop::expand_library_query(endpoint.toStdString(), query.toStdString())) {
            result.terms.append(utf8(term));
        }
        result.status = result.terms.isEmpty() ? QStringLiteral("empty") : QStringLiteral("ready");
    } catch (const rust::Error& error) {
        result.status =
            QByteArrayView(error.what()) == QByteArrayView("search_cloud_route_unavailable")
                ? QStringLiteral("route")
                : QStringLiteral("unavailable");
    }
    return result;
}

} // namespace

LibraryLookupController::LibraryLookupController(
    QString catalogPath,
    QString runtimeEndpoint,
    QObject* parent
) :
    QObject(parent), catalog_path_(std::move(catalogPath)),
    runtime_endpoint_(std::move(runtimeEndpoint)) {
    debounce_.setSingleShot(true);
    debounce_.setInterval(145);
    connect(&debounce_, &QTimer::timeout, this, &LibraryLookupController::startLookup);
}

void LibraryLookupController::lookup(
    const QString& query,
    const QStringList& eligibleIds,
    int revision,
    bool wholeMemory
) {
    const auto normalized = query.simplified();
    if (normalized == query_
        && (normalized.isEmpty()
            || (eligibleIds == ids_ && revision == revision_ && wholeMemory == whole_memory_)))
        return;
    if (normalized != query_) {
        query_ = normalized;
        resetExpansion();
    }
    ids_ = query_.isEmpty() ? QStringList{} : eligibleIds;
    revision_ = revision;
    whole_memory_ = wholeMemory;
    scheduleLookup();
}

void LibraryLookupController::scheduleLookup() {
    ++search_generation_;
    failed_ = false;
    running_ = !query_.isEmpty() && (whole_memory_ || !ids_.isEmpty());
    if (running_) {
        debounce_.start();
    } else {
        debounce_.stop();
        results_generation_ = search_generation_;
        results_query_ = query_;
        matches_.clear();
        emit matchesChanged();
    }
    emit stateChanged();
}

void LibraryLookupController::startLookup() {
    if (search_working_ || debounce_.isActive() || !running_
        || search_started_ == search_generation_)
        return;
    search_working_ = true;
    search_started_ = search_generation_;
    auto* watcher = new QFutureWatcher<LookupOutcome>(this);
    connect(
        watcher,
        &QFutureWatcher<LookupOutcome>::finished,
        this,
        [this, watcher, generation = search_generation_, query = query_] {
            const auto outcome = watcher->result();
            watcher->deleteLater();
            search_working_ = false;
            if (generation == search_generation_) {
                running_ = false;
                failed_ = !outcome.ok;
                results_generation_ = generation;
                results_query_ = query;
                matches_ = outcome.rows;
                emit matchesChanged();
                emit stateChanged();
            }
            startLookup();
        }
    );
    watcher->setFuture(
        QtConcurrent::run(searchCatalog, catalog_path_, query_, expansions_, ids_, whole_memory_)
    );
}

void LibraryLookupController::prepareRecords(int revision) {
    records_requested_ = revision;
    startRecords();
}

void LibraryLookupController::startRecords() {
    if (records_working_ || records_requested_ == records_started_)
        return;
    records_working_ = true;
    records_started_ = records_requested_;
    auto* watcher = new QFutureWatcher<QVariant>(this);
    connect(
        watcher,
        &QFutureWatcher<QVariant>::finished,
        this,
        [this, watcher, revision = records_started_] {
            const auto records = watcher->result();
            watcher->deleteLater();
            records_working_ = false;
            if (revision == records_requested_)
                emit recordsReady(revision, records);
            startRecords();
        }
    );
    watcher->setFuture(QtConcurrent::run(readSearchRecords, catalog_path_));
}

void LibraryLookupController::lookupPassages(
    const QString& assetId,
    const QString& query,
    int revision
) {
    if (passage_asset_ == assetId && passage_query_ == query && passage_revision_ == revision)
        return;
    passage_asset_ = assetId;
    passage_query_ = query;
    passage_revision_ = revision;
    ++passage_generation_;
    if (!passages_.isEmpty()) {
        passages_.clear();
        emit passagesChanged();
    }
    startPassages();
}

void LibraryLookupController::startPassages() {
    if (passage_working_ || passage_asset_.isEmpty() || passage_query_.isEmpty()
        || passage_started_ == passage_generation_)
        return;
    passage_working_ = true;
    passage_started_ = passage_generation_;
    auto* watcher = new QFutureWatcher<QVariantList>(this);
    connect(
        watcher,
        &QFutureWatcher<QVariantList>::finished,
        this,
        [this, watcher, generation = passage_generation_] {
            const auto rows = watcher->result();
            watcher->deleteLater();
            passage_working_ = false;
            if (generation == passage_generation_) {
                passages_ = rows;
                emit passagesChanged();
            }
            startPassages();
        }
    );
    watcher->setFuture(
        QtConcurrent::run(findPassages, catalog_path_, passage_asset_, passage_query_)
    );
}

void LibraryLookupController::expand(const QString& query) {
    if (cloud_working_ || query_.isEmpty() || query.simplified() != query_
        || query_.toUcs4().size() > 240 || cloud_status_ == QStringLiteral("ready"))
        return;
    cloud_working_ = true;
    cloud_status_.clear();
    const auto generation = ++cloud_generation_;
    emit cloudChanged();

    auto* watcher = new QFutureWatcher<ExpansionOutcome>(this);
    connect(
        watcher,
        &QFutureWatcher<ExpansionOutcome>::finished,
        this,
        [this, watcher, generation] {
            const auto outcome = watcher->result();
            watcher->deleteLater();
            cloud_working_ = false;
            if (generation == cloud_generation_) {
                expansions_ = outcome.terms;
                cloud_status_ = outcome.status;
                if (!expansions_.isEmpty())
                    scheduleLookup();
            }
            emit cloudChanged();
        }
    );
    watcher->setFuture(QtConcurrent::run(expandQuery, runtime_endpoint_, query_));
}

void LibraryLookupController::resetExpansion() {
    const bool announce = !cloud_status_.isEmpty();
    ++cloud_generation_;
    expansions_.clear();
    cloud_status_.clear();
    if (announce)
        emit cloudChanged();
}

void LibraryLookupController::setRuntimeEndpoint(const QString& endpoint) {
    if (endpoint == runtime_endpoint_)
        return;
    runtime_endpoint_ = endpoint;
    const bool had_expansions = !expansions_.isEmpty();
    resetExpansion();
    if (had_expansions)
        scheduleLookup();
}
