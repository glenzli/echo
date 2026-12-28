//! Audio Space is the Sound Wall projection controller. It owns collection
//! admission, search/sort, selected identity and browse presentation routing;
//! sidebar, wall, sound tape, focus view, filter state and inspector remain
//! independent.

import QtQuick
import "SourceDisclosure.js" as Disclosure
import QtQuick.Controls
import QtQuick.Layouts
import EchoDesktop

Item {
    id: workspace

    property var selectedAsset: null
    property string selectedFilter: "revisit"
    property string searchText: ""
    property string sortMode: "date"
    property string viewMode: "grid"
    property string tapeScope: "memories"
    property bool includeGeneratedSources: false
    property int excludedGeneratedCount: 0
    property int preferredCardWidth: 224
    property bool likedOnly: false
    property int minimumRating: 0
    property bool speechOnly: false
    property string analysisFilter: "all"
    property var allAssets: []
    property bool catalogInitialized: false
    property bool fullProjectionLoaded: false
    property var searchRecords: null
    property var searchDetail: null
    property var selectionBeforeSearchRecords: null
    property bool searchStatusesDirty: false
    property bool showingIndexedRows: false
    property var filteredAssets: []
    property var tapeExcludedAssets: []
    property int searchRevision: 0
    property var searchEvidence: ({})
    property var searchMetadata: Object.create(null)
    property bool assistantOpen: false
    property var processingRecipes: []
    property int processingRecipeModelRevision: 0
    property var processingHistory: []
    property int processingHistoryModelRevision: 0
    property string processingRecipeNotice: ""
    property string lastProcessingRecipeBatchId: ""
    property var jobStats: ({
            pending: 0,
            running: 0,
            done: 0,
            failed: 0
        })

    readonly property bool revisitActive: selectedFilter === "revisit" && viewMode === "grid" && normalizedSearchText().length === 0
    readonly property bool searching: normalizedSearchText().length > 0
    readonly property bool searchProjectionActive: searching && viewMode === "grid" && !fullProjectionLoaded
    readonly property bool preparingSearchRecords: searchProjectionActive && searchRecords === null
    readonly property bool wholeMemorySearch: searchProjectionActive && (selectedFilter === "all" || selectedFilter === "revisit")
        && !likedOnly && minimumRating === 0 && !speechOnly && analysisFilter === "all" && advancedFilterState.activeCount === 0
    readonly property var catalogRows: fullProjectionLoaded ? allAssets : (searchRecords ?? [])
    readonly property var browseResults: showingIndexedRows ? [] : filteredAssets
    readonly property bool assistantCurrent: uiPrefs.localSearchAssist && workspace.searching
        && libraryAssistant.query === normalizedSearchText()
    readonly property bool assistantReviewed: assistantCurrent
        && (libraryAssistant.status === "found" || libraryAssistant.status === "noEvidence")
    readonly property bool assistantBusy: assistantCurrent
        && (libraryAssistant.status === "pending" || libraryAssistant.status === "running")
    readonly property bool searchBusy: preparingSearchRecords || libraryLookup.running
        || semanticSearch.running || libraryLookup.cloudRunning || assistantBusy
    readonly property int visibleAssetCount: revisitActive ? revisitState.visibleAssetCount : filteredAssets.length
    readonly property bool listeningAvailable: !preparingSearchRecords && (fullProjectionLoaded || searchProjectionActive
        ? filteredAssets.length > 0 || (tapeScope !== "originals" && tapeExcludedAssets.length > 0)
        : (revisitState.navigation?.counts?.all ?? 0) > 0)
    readonly property string cardDensity: preferredCardWidth <= 205 ? "overview" : preferredCardWidth <= 330 ? "browse" : "rich"
    readonly property int incompleteAnalysisCount: catalogRows.filter(asset => !(asset.assemblyId || asset.isAssembly) && asset.analysisState !== "done").length
    readonly property int failedAnalysisCount: catalogRows.filter(asset => asset.analysisState === "failed" || asset.analysisState === "cancelled").length
    readonly property int manualAnalysisCount: catalogRows.filter(asset => asset.analysisRecovery === "manual").length
    readonly property var selectedAssetIds: soundSelection.selectedIds

    signal openProjectRequested(string assemblyId)
    signal openLibraryRequested
    signal assemblyRequested(var assetIds, string layout)
    signal relatedSoundsRequested(string id)
    signal listeningVersionsRequested(var asset)

    SoundFilterState {
        id: advancedFilterState
        assets: workspace.catalogRows
    }

    SoundAlbumState {
        id: albumState
        catalogBackend: backend
    }

    RevisitState {
        id: revisitState
        catalogBackend: backend
        assets: workspace.fullProjectionLoaded ? workspace.allAssets : null
        userAlbums: albumState.userAlbums
    }

    SoundMultiSelectionState {
        id: soundSelection
        assets: workspace.filteredAssets

        onPrimaryIdChanged: {
            if (primaryId)
                workspace.syncSelectedRecording();
        }
    }

    function fileName(path: string): string {
        const normalized = path.replace(/\\/g, "/");
        return normalized.substring(normalized.lastIndexOf("/") + 1);
    }

    function normalizedSearchText(): string {
        return searchText.trim().replace(/\s+/g, " ");
    }

    onTapeScopeChanged: { selectedFilter = "all"; refreshAssets(); }
    onViewModeChanged: refreshAssets()
    onIncludeGeneratedSourcesChanged: refreshAssets()
    onAssistantOpenChanged: if (assistantOpen && assistantSidebar.mode === 1) refilter()
    onSelectedAssetChanged: {
        refreshSearchPassages();
        if (libraryCodex.allowed || libraryCodex.externalConnected)
            libraryCodex.setSelected(visible && selectedAsset ? selectedAsset.id : "");
    }
    onSearchTextChanged: {
        if (!normalizedSearchText()) {
            searchMetadata = Object.create(null);
            if (showingIndexedRows)
                searchRevision += 1;
        }
    }
    onVisibleChanged: {
        if (visible)
            refilter();
        else {
            libraryAssistant.consider("", [], [], searchRevision, false);
            publishCodexScope([]);
        }
    }

    function refreshAssets(): void {
        catalogInitialized = true;
        if (fullProjectionLoaded || needsFullProjection()) {
            loadCatalogAssets();
        } else {
            searchRecords = null;
            searchDetail = null;
            searchMetadata = Object.create(null);
            searchRevision += 1;
        }
        albumState.refresh();
    }

    function needsFullProjection(): bool {
        if (searchProjectionActive)
            return false;
        return !revisitActive || sortMode !== "date" || likedOnly || minimumRating > 0
            || speechOnly || analysisFilter !== "all" || advancedFilterState.activeCount > 0
            || libraryCodex.externalConnected
            || (libraryCodex.allowed && assistantOpen && assistantSidebar.mode === 1);
    }

    function loadCatalogAssets(): void {
        searchMetadata = Object.create(null);
        const inTape = viewMode === "tape";
        const scoped = backend.listAssets(inTape && tapeScope === "originals").filter(asset => inTape && tapeScope === "materials" ? asset.inMaterials : asset.inMemory);
        const assets = [];
        const excluded = [];
        for (const sound of scoped) {
            if (inTape && !Disclosure.eligible(sound, tapeScope, includeGeneratedSources))
                excluded.push(sound);
            else
                assets.push(sound);
        }
        tapeExcludedAssets = excluded;
        excludedGeneratedCount = excluded.length;
        allAssets = assets;
        fullProjectionLoaded = true;
        searchRecords = null;
        searchDetail = null;
        searchRevision += 1;
    }

    function ensureFullProjection(): bool {
        if (fullProjectionLoaded)
            return false;
        loadCatalogAssets();
        refreshRevisit();
        return true;
    }

    function refreshRevisit(): void {
        revisitState.refresh(soundSelection.selectedIds, libraryCodex.allowed || libraryCodex.externalConnected);
    }

    function refreshAnalysisStatuses(): void {
        jobStats = backend.jobStats();
        if (!catalogInitialized)
            return;
        if (preparingSearchRecords) {
            searchStatusesDirty = true;
            return;
        }
        const compact = searchProjectionActive && searchRecords !== null;
        if (!fullProjectionLoaded && !compact) {
            refreshRevisit();
            refilter();
            return;
        }
        const projected = backend.analysisStatuses();
        if (projected.length === 0)
            return;
        const byId = {};
        for (const status of projected)
            byId[status.assetId] = status;
        const selectedId = selectedAsset !== null ? selectedAsset.id : "";
        let changed = false;
        const update = (asset, summary) => {
            const status = byId[asset.id];
            if (status === undefined
                    || (asset.analysisState === status.state
                        && asset.analysisRecovery === status.recovery
                        && (summary || (asset.analysisStage === status.stage
                                        && asset.analysisErrorCode === status.errorCode
                                        && asset.analysisProgress === status.progress
                                        && asset.analysisAttempts === status.attempts))))
                return asset;
            changed = true;
            const next = Object.assign({}, asset, {
                analysisState: status.state,
                analysisRecovery: status.recovery
            });
            if (!summary) {
                next.analysisStage = status.stage;
                next.analysisErrorCode = status.errorCode;
                next.analysisProgress = status.progress;
                next.analysisAttempts = status.attempts;
            }
            return next;
        };
        if (compact) {
            const rows = searchRecords.map(asset => update(asset, true));
            if (changed) {
                searchRecords = rows;
                refilter();
            }
            if (searchDetail && searchDetail.id === soundSelection.primaryId) {
                searchDetail = update(searchDetail, false);
                selectedAsset = searchDetail;
            }
            return;
        }
        const assets = allAssets.map(asset => update(asset, false));
        const excluded = tapeExcludedAssets.map(asset => update(asset, false));
        if (!changed)
            return;
        allAssets = assets;
        tapeExcludedAssets = excluded;
        refilter();
        const refreshed = assetForId(selectedId);
        if (refreshed !== null)
            selectedAsset = refreshed;
    }

    function resultForId(assetId: string): var {
        for (const asset of filteredAssets) {
            if (asset.id === assetId)
                return asset;
        }
        return null;
    }

    function assetForId(assetId: string): var {
        const row = resultForId(assetId);
        if (!searchProjectionActive || row === null)
            return row;
        if (searchDetail?.id === assetId)
            return searchDetail;
        const details = backend.listSourceAssets("explicit", [assetId]);
        const asset = details?.[0];
        if (!asset?.inMemory)
            return null;
        if (assetId === soundSelection.primaryId)
            searchDetail = asset;
        return asset;
    }

    function recordingDetails(ids: var): var {
        if (!ids.length)
            return [];
        const details = backend.listSourceAssets("explicit", ids) ?? [];
        const byId = new Map(details.map(asset => [asset.id, asset]));
        return ids.map(id => byId.get(id)).filter(asset => !!asset);
    }

    function selectedRecordings(): var {
        if (searchProjectionActive)
            return recordingDetails(soundSelection.selectedIds).filter(asset => asset.inMemory);
        return soundSelection.selectedIds.map(id => resultForId(id)).filter(asset => !!asset);
    }

    function hydrateSearchSelection(): void {
        if (searchProjectionActive)
            selectedAsset = assetForId(soundSelection.primaryId);
    }

    function syncSelectedRecording(): void {
        const id = soundSelection.primaryId;
        if (!searchProjectionActive) {
            selectedAsset = resultForId(id);
        } else if (id && searchDetail?.id === id) {
            selectedAsset = searchDetail;
        } else {
            selectedAsset = null;
            if (id)
                Qt.callLater(hydrateSearchSelection);
        }
    }

    function selectAssetOnly(asset: var): void {
        if (!searchProjectionActive)
            selectedAsset = asset;
        soundSelection.selectOnly(asset !== null ? asset.id : "");
        if (searchProjectionActive)
            syncSelectedRecording();
        if (preparingSearchRecords)
            rememberSearchSelection(true);
    }

    function revealLibraryAsset(id: string): void {
        setSearchText("");
        selectFilter("all");
        clearAllFilters();
        const sound = assetForId(id);
        if (sound !== null)
            selectAssetOnly(sound);
    }

    function openListeningMode(): void {
        const compact = searchProjectionActive;
        if (!compact && ensureFullProjection())
            refilter();
        const selected = new Set(soundSelection.selectedIds);
        const multiple = selected.size > 1;
        let sounds = filteredAssets;
        if (multiple)
            sounds = filteredAssets.filter(asset => selected.has(asset.id));
        else if (viewMode === "tape" && tapeScope !== "originals" && tapeExcludedAssets.length > 0)
            sounds = projectResults(collectionCandidates(filteredAssets.concat(tapeExcludedAssets))).assets;
        if (compact)
            sounds = recordingDetails(sounds.map(sound => sound.id)).filter(asset => asset.inMemory);
        listeningMode.session.order = uiPrefs.listeningOrder;
        listeningMode.session.gapMillis = uiPrefs.listeningGap;
        listeningMode.present(sounds, multiple ? qsTr("Selected sounds") : collectionTitle(),
                              viewMode === "tape" ? tapeScope : "memories",
                              viewMode === "tape" && includeGeneratedSources);
    }

    ListeningMode {
        id: listeningMode
        transport: player
        catalogBackend: backend
        passageStore: passageLibrary
    }

    PassageBookmarkDialog { id: passageBookmark }
    PassageQueuesDialog {
        id: passageQueues
        onListenRequested: (sounds, name, excluded, savedQueueId, position) =>
            listeningMode.presentPassages(sounds, name, excluded, uiPrefs.listeningGap, savedQueueId, position)
        onRevealRequested: id => {
            workspace.revealLibraryAsset(id);
            workspace.assistantOpen = false;
        }
    }

    Shortcut {
        sequence: "Ctrl+Shift+L"
        enabled: workspace.visible && workspace.listeningAvailable && !listeningMode.visible
        onActivated: workspace.openListeningMode()
    }

    function activateAsset(asset: var, modifiers: int): void {
        if (asset === null)
            return;
        if (modifiers !== 0 && !searchProjectionActive && ensureFullProjection())
            refilter();
        soundSelection.activate(asset.id, modifiers);
        syncSelectedRecording();
        if (preparingSearchRecords)
            rememberSearchSelection(true);
    }

    function refreshProcessingRecipes(): void {
        processingRecipes = backend.listProcessingRecipes();
        processingRecipeModelRevision += 1;
    }

    function presentProcessingRecipesFor(targetIds: var, targetLabel: string): void {
        refreshProcessingRecipes();
        processingRecipeApplyDialog.recipeModel = processingRecipes;
        processingRecipeApplyDialog.modelRevision = processingRecipeModelRevision;
        processingRecipeApplyDialog.selectedRecipeId = processingRecipes.length > 0 ? processingRecipes[0].id : "";
        processingRecipeApplyDialog.mergeMode = "merge";
        processingRecipeApplyDialog.targetIds = targetIds;
        processingRecipeApplyDialog.targetLabel = targetLabel;
        processingRecipeApplyDialog.present();
    }

    function presentProcessingRecipes(): void {
        presentProcessingRecipesFor(filteredAssets.map(asset => asset.id), qsTr("Current results · %1 sounds").arg(filteredAssets.length));
    }

    function presentSelectedProcessingRecipes(): void {
        presentProcessingRecipesFor(soundSelection.selectedIds.slice(), qsTr("Selected sounds · %1").arg(soundSelection.selectedCount));
    }

    function presentProcessingRecipeManager(): void {
        refreshProcessingRecipeManager("");
        processingRecipeManagerDialog.sourceAssetId = selectedAsset !== null ? selectedAsset.id : "";
        processingRecipeManagerDialog.sourceLabel = selectedAsset !== null ? fileName(selectedAsset.path) : "";
        processingRecipeManagerDialog.canUpdateFromSource = selectedAsset !== null && Number(selectedAsset.adjustmentRevision || 0) > 0;
        processingRecipeManagerDialog.present();
    }

    function refreshProcessingRecipeManager(preferredId: string): void {
        refreshProcessingRecipes();
        processingRecipeManagerDialog.recipeModel = processingRecipes;
        processingRecipeManagerDialog.modelRevision = processingRecipeModelRevision;
        const stillExists = processingRecipes.some(recipe => recipe.id === preferredId);
        processingRecipeManagerDialog.selectedRecipeId = stillExists ? preferredId : processingRecipes.length > 0 ? processingRecipes[0].id : "";
    }

    function refreshProcessingHistory(): void {
        processingHistory = backend.listProcessingRecipeHistory();
        processingHistoryModelRevision += 1;
    }

    function presentProcessingHistory(): void {
        refreshProcessingHistory();
        processingHistoryDialog.present();
    }

    function applyProcessingRecipe(recipeId: string, mergeMode: string, targetIds: var): void {
        const receipt = backend.applyProcessingRecipe(recipeId, targetIds, mergeMode);
        if (!receipt || !receipt.batchId) {
            processingRecipeNotice = qsTr("The processing recipe could not be applied.");
            lastProcessingRecipeBatchId = "";
        } else {
            processingRecipeNotice = qsTr("%1 updated · %2 unchanged · %3 failed").arg(receipt.updatedCount).arg(receipt.unchangedCount).arg(receipt.failedCount);
            lastProcessingRecipeBatchId = receipt.batchId;
            refreshProcessingHistory();
        }
        processingRecipeNoticePopup.open();
        processingRecipeNoticeTimer.restart();
    }

    function revertLastProcessingRecipeApplication(): void {
        if (lastProcessingRecipeBatchId.length === 0)
            return;
        revertProcessingRecipeBatch(lastProcessingRecipeBatchId);
    }

    function revertProcessingRecipeBatch(batchId: string): void {
        if (batchId.length === 0)
            return;
        const receipt = backend.revertProcessingRecipeApplication(batchId);
        if (!receipt || !receipt.revertId) {
            processingRecipeNotice = qsTr("The processing recipe application could not be undone.");
        } else {
            processingRecipeNotice = qsTr("%1 restored · %2 conflicts · %3 failed").arg(receipt.restoredCount).arg(receipt.conflictCount).arg(receipt.failedCount);
            if (lastProcessingRecipeBatchId === batchId)
                lastProcessingRecipeBatchId = "";
        }
        refreshProcessingHistory();
        processingRecipeNoticePopup.open();
        processingRecipeNoticeTimer.restart();
    }

    function reconcileAlbumFilter(): void {
        if (selectedFilter.startsWith("user-album:")) {
            const albumId = Number(selectedFilter.substring(11));
            if (albumState.userAlbum(albumId) === null)
                selectedFilter = "all";
        } else if (selectedFilter.startsWith("suggested-album:")) {
            const key = selectedFilter.substring(16);
            if (albumState.suggestedAlbum(key) === null)
                selectedFilter = "all";
        }
    }

    function collectionTitle(): string {
        if (selectedFilter === "revisit")
            return qsTr("Revisit");
        if (selectedFilter === "recent")
            return qsTr("Recently added");
        if (selectedFilter === "listened")
            return qsTr("Recently listened");
        if (selectedFilter === "liked")
            return qsTr("Liked");
        if (selectedFilter === "five-star")
            return qsTr("5 stars");
        if (selectedFilter === "has-speech")
            return qsTr("With speech");
        if (selectedFilter === "missing")
            return qsTr("Missing originals");
        if (selectedFilter.startsWith("user-album:")) {
            const album = albumState.userAlbum(Number(selectedFilter.substring(11)));
            if (album !== null)
                return album.name;
        }
        if (selectedFilter.startsWith("suggested-album:")) {
            const album = albumState.suggestedAlbum(selectedFilter.substring(16));
            if (album !== null)
                return album.label;
        }
        if (viewMode === "tape" && tapeScope === "materials")
            return qsTr("Materials");
        if (viewMode === "tape" && tapeScope === "originals")
            return qsTr("Original tape");
        return qsTr("Memory library");
    }

    function collectionMemberIds(): var {
        let album;
        if (selectedFilter.startsWith("user-album:"))
            album = albumState.userAlbum(Number(selectedFilter.substring(11)));
        else if (selectedFilter.startsWith("suggested-album:"))
            album = albumState.suggestedAlbum(selectedFilter.substring(16));
        else
            return null;
        return new Set(album === null ? [] : album.memberIds);
    }

    function matchesCollection(asset: var, memberIds: var): bool {
        if (memberIds !== null) {
            return memberIds.has(asset.id);
        }
        if (selectedFilter === "all" || selectedFilter === "revisit") {
            return true;
        }
        if (selectedFilter === "recent") {
            return asset.importedAtMillis >= Date.now() - 7 * 86400000;
        }
        if (selectedFilter === "listened") {
            return Number(asset.lastListenedAtMillis || 0) > 0;
        }
        if (selectedFilter === "liked") {
            return asset.liked;
        }
        if (selectedFilter === "five-star") {
            return asset.rating === 5;
        }
        if (selectedFilter === "has-speech") {
            return asset.textPreview.length > 0;
        }
        if (selectedFilter === "missing") {
            return asset.pathStatus === "missing";
        }
        return false;
    }

    function currentSearchEvidence(query: string): var {
        const evidence = Object.create(null);
        if (query.length === 0)
            return evidence;
        if (libraryLookup.matchesCurrent && libraryLookup.resultsQuery === query) {
            let order = 0;
            for (const hit of libraryLookup.matches) {
                if (!hit.expanded || libraryLookup.cloudStatus === "ready") {
                    evidence[hit.id] = {
                        evidence: hit.evidence,
                        snippet: hit.snippet,
                        matchQuery: hit.matchQuery,
                        expanded: hit.expanded,
                        lexical: !hit.expanded && hit.evidence === "transcript",
                        rank: hit.expanded ? 1.2 + 0.1 / (order + 1) : 2 + hit.quality + 0.25 / (order + 1)
                    };
                    ++order;
                }
            }
        }
        if (semanticSearch.resultsQuery === query) {
            for (const hit of semanticSearch.results) {
                if (!evidence[hit.id])
                    evidence[hit.id] = { evidence: "semantic", rank: hit.score };
            }
        }
        if (assistantReviewed && libraryAssistant.status === "found") {
            let order = 0;
            for (const hit of libraryAssistant.hits) {
                evidence[hit.id] = {
                    evidence: "confirmed",
                    snippet: hit.text,
                    passage: hit,
                    rank: 8 + 0.25 / (++order)
                };
            }
        }
        return evidence;
    }

    function matchesFacets(asset: var): bool {
        const analysisMatches = analysisFilter === "all" || analysisFilter === "incomplete" && asset.analysisState !== "done" || analysisFilter === "failed" && (asset.analysisState === "failed" || asset.analysisState === "cancelled");
        return analysisMatches && (!likedOnly || asset.liked) && (minimumRating === 0 || asset.rating >= minimumRating) && (!speechOnly || asset.textPreview.length > 0) && advancedFilterState.matches(asset);
    }

    function collectionCandidates(assets: var): var {
        const memberIds = collectionMemberIds();
        return assets.filter(asset => matchesCollection(asset, memberIds) && matchesFacets(asset));
    }

    function metadataKey(text: string): string {
        return text.toLocaleLowerCase().replace(/[\s_,.，。:：/\\–—-]+/g, " ").trim();
    }

    function searchableMetadata(asset: var): var {
        let entry = searchMetadata[asset.id];
        if (entry === undefined) {
            const name = fileName(asset.displayPath || asset.path);
            const metadata = [name, asset.soundCaption, asset.summary, asset.eventType,
                asset.mood, asset.language, asset.sourceTitle, asset.sourceLocation,
                asset.keywords.join(" ")].join(" ");
            entry = { name: metadataKey(name), words: metadataKey(metadata),
                      literal: metadata.toLocaleLowerCase(), preview: (asset.textPreview || "").toLocaleLowerCase() };
            searchMetadata[asset.id] = entry;
        }
        return entry;
    }

    function projectResults(candidates: var, metadataOnly = false): var {
        const query = normalizedSearchText();
        const evidence = metadataOnly ? Object.create(null) : currentSearchEvidence(query);
        const literalQuery = searchText.trim().toLocaleLowerCase();
        const key = metadataKey(query);
        const terms = key.length > 0 ? key.split(" ") : [];
        const ranks = Object.create(null);
        const admitted = [];
        for (const asset of candidates) {
            if (query.length > 0) {
                const metadata = searchableMetadata(asset);
                const named = key.length > 0 && metadata.name.includes(key);
                const literal = metadata.literal.includes(literalQuery)
                    || (key.length > 0 && metadata.words.includes(key));
                const reordered = terms.length > 1 && terms.every(term => term.length >= 2 && metadata.words.includes(term));
                const preview = metadata.preview.includes(literalQuery);
                const hit = evidence[asset.id];
                if (!hit && !literal && !reordered && !preview)
                    continue;
                if (!metadataOnly && assistantReviewed && !hit?.passage && !hit?.lexical && !hit?.expanded && !literal && !preview)
                    continue;
                const directRank = named ? 6 : literal ? 5.4 : preview ? 5.1 : reordered ? 2.7 : 0;
                ranks[asset.id] = Math.max(directRank, hit?.rank ?? 0);
                if (!metadataOnly && (!hit || directRank > hit.rank && hit.evidence === "semantic")) {
                    evidence[asset.id] = preview && !literal
                        ? { evidence: "transcript", snippet: asset.textPreview }
                        : { evidence: "metadata" };
                }
            }
            admitted.push(asset);
        }
        admitted.sort((left, right) => {
            if (query.length > 0) {
                const relevance = ranks[right.id] - ranks[left.id];
                if (Math.abs(relevance) > 0.000001)
                    return relevance;
            }
            if (selectedFilter === "listened") {
                return Number(right.lastListenedAtMillis || 0) - Number(left.lastListenedAtMillis || 0);
            }
            if (sortMode === "duration") {
                return right.durationMillis - left.durationMillis;
            }
            if (sortMode === "rating") {
                return right.rating - left.rating || right.importedAtMillis - left.importedAtMillis;
            }
            const leftTime = left.recordedAtMillis > 0 ? left.recordedAtMillis : left.importedAtMillis;
            const rightTime = right.recordedAtMillis > 0 ? right.recordedAtMillis : right.importedAtMillis;
            return rightTime - leftTime;
        });
        return { assets: admitted, evidence: evidence };
    }

    function rememberSearchSelection(manual: bool): void {
        selectionBeforeSearchRecords = {
            ids: soundSelection.selectedIds.slice(),
            primary: soundSelection.primaryId,
            inspector: selectedAsset?.id ?? "",
            manualQuery: manual ? normalizedSearchText() : ""
        };
    }

    function showIndexedSearch(query: string): void {
        if (selectionBeforeSearchRecords === null)
            rememberSearchSelection(false);
        libraryLookup.lookup(wholeMemorySearch ? query : "", [], searchRevision, wholeMemorySearch);
        const indexed = wholeMemorySearch && libraryLookup.matchesCurrent && libraryLookup.resultsQuery === query;
        // Let a whole-library lookup publish before preparing the broader metadata.
        // A filtered collection needs its exact membership before it can query the index.
        if (indexed || !wholeMemorySearch)
            libraryLookup.prepareRecords(searchRevision);
        const evidence = indexed ? currentSearchEvidence(query) : Object.create(null);
        const rows = indexed ? libraryLookup.matches.filter(hit => evidence[hit.id])
            .map(hit => ({id: hit.id, path: hit.path})) : [];
        rows.sort((left, right) => evidence[right.id].rank - evidence[left.id].rank);
        searchEvidence = evidence;
        showingIndexedRows = true;
        filteredAssets = rows;
        soundSelection.reconcile();
        syncSelectedRecording();
        refreshSearchPassages();
        publishCodexScope([]);
        libraryAssistant.consider("", [], [], searchRevision, false);
    }

    function publishSearchResults(projection: var, previous = null): void {
        const admitted = projection.assets;
        const priorSelection = previous === null ? (selectedAsset?.id ?? "") : previous.inspector;
        searchEvidence = projection.evidence;
        filteredAssets = admitted;
        showingIndexedRows = false;
        if (previous === null)
            soundSelection.reconcile();
        else
            soundSelection.restore(previous.ids, previous.primary);
        if (soundSelection.selectedCount > 0) {
            syncSelectedRecording();
        } else if (priorSelection && admitted.some(asset => asset.id === priorSelection)) {
            soundSelection.selectOnly(priorSelection);
            syncSelectedRecording();
        } else {
            selectAssetOnly(admitted.length > 0 ? admitted[0] : null);
        }
        refreshSearchPassages();
    }

    function metadataSelection(candidates: var, previous: var): var {
        const rows = projectResults(candidates, true).assets;
        const ids = soundSelection.orderedUnique(previous.ids, rows);
        if (ids.length === 0) {
            const fallback = rows.some(asset => asset.id === previous.inspector)
                ? previous.inspector : (rows[0]?.id ?? "");
            if (fallback)
                ids.push(fallback);
        }
        const primary = ids.includes(previous.primary) ? previous.primary : (ids[0] ?? "");
        return {ids: ids, primary: primary, inspector: primary};
    }

    function refilter(): void {
        if (!catalogInitialized)
            return;
        if (needsFullProjection())
            ensureFullProjection();
        const query = normalizedSearchText();
        if (preparingSearchRecords) {
            showIndexedSearch(query);
            return;
        }
        const candidates = collectionCandidates(fullProjectionLoaded || searchProjectionActive ? catalogRows : revisitState.homeAssets);
        publishCodexScope(candidates);
        const scope = viewMode === "tape" ? candidates.concat(collectionCandidates(tapeExcludedAssets)) : candidates;
        const eligible = query.length > 0 && !wholeMemorySearch ? scope.map(asset => asset.id) : [];
        libraryLookup.lookup(query, eligible, searchRevision, wholeMemorySearch);
        const seeds = semanticSearch.resultsQuery === query ? semanticSearch.results.map(hit => hit.id) : [];
        const indexCurrent = libraryLookup.matchesCurrent && libraryLookup.resultsQuery === query;
        const directTranscript = indexCurrent && libraryLookup.matches.some(hit =>
            !hit.expanded && hit.evidence === "transcript" && hit.quality === 3 && candidates.some(asset => asset.id === hit.id));
        const assist = visible && uiPrefs.localSearchAssist && query.length > 0;
        libraryAssistant.consider(assist ? query : "", assist ? candidates.map(asset => asset.id) : [], seeds,
                                  searchRevision, directTranscript);
        let previous = selectionBeforeSearchRecords;
        selectionBeforeSearchRecords = null;
        // Reproduce the initial selection from direct metadata if the user has
        // not picked a result from this query's index preview.
        if (previous && previous.manualQuery !== query && indexCurrent && libraryLookup.matches.length > 0)
            previous = metadataSelection(candidates, previous);
        publishSearchResults(projectResults(candidates), previous);
    }

    function publishCodexScope(candidates: var): void {
        if (libraryCodex.allowed || libraryCodex.externalConnected) {
            const ids = !visible ? [] : fullProjectionLoaded || searchProjectionActive
                ? candidates.map(asset => asset.id)
                : (revisitState.navigation?.memoryIds ?? []);
            libraryCodex.setScope(ids, searchRevision,
                                  visible && selectedAsset ? selectedAsset.id : "");
        }
    }

    Connections {
        target: libraryCodex
        function onAccessChanged(): void {
            if (workspace.catalogInitialized && !workspace.fullProjectionLoaded && !workspace.needsFullProjection())
                workspace.refreshRevisit();
            workspace.refilter();
        }
    }

    Connections {
        target: assistantSidebar
        function onModeChanged(): void {
            if (workspace.assistantOpen && assistantSidebar.mode === 1)
                workspace.refilter();
        }
    }

    Connections {
        target: uiPrefs
        function onLanguageModeChanged(): void {
            workspace.searchMetadata = Object.create(null);
            workspace.refilter();
        }
    }

    function refreshSearchPassages(): void {
        const query = normalizedSearchText();
        const asset = selectedAsset;
        const hit = asset ? searchEvidence[asset.id] : null;
        const hasTranscriptMatch = query.length > 0 && hit?.evidence === "transcript";
        libraryLookup.lookupPassages(
            hasTranscriptMatch ? asset.id : "",
            hasTranscriptMatch ? (hit.matchQuery || query) : "",
            searchRevision
        );
    }

    function inspectorPassages(): var {
        if (!searching || !selectedAsset)
            return [];
        const checked = searchEvidence[selectedAsset.id]?.passage;
        return checked ? [checked] : libraryLookup.passages;
    }

    function localAssistantHits(): var {
        if (assistantReviewed)
            return libraryAssistant.hits;
        if (assistantCurrent && libraryAssistant.status === "direct" && selectedAsset) {
            const id = selectedAsset.id;
            return libraryLookup.passages.map(passage => Object.assign({}, passage, {id: id}));
        }
        return [];
    }

    function assistantRecordingName(id: string): string {
        const asset = resultForId(id);
        return asset ? (asset.soundCaption || asset.sourceTitle || fileName(asset.displayPath || asset.path)) : qsTr("Recording");
    }

    function codexRecordingName(id: string): string {
        const asset = catalogRows.find(sound => sound.id === id);
        return asset ? (asset.soundCaption || asset.sourceTitle || fileName(asset.displayPath || asset.path)) : qsTr("Recording");
    }

    function applyCodexProposal(id: string): void {
        const proposal = libraryCodex.takeProposal(id, true);
        if (!proposal.id)
            return;
        if (ensureFullProjection())
            refilter();
        const sounds = proposal.matches.map(match => allAssets.find(asset => asset.id === match.assetId));
        if (sounds.some(asset => !asset)) {
            libraryCodex.reportProposal(id, false);
            return;
        }
        if (proposal.kind === "listening") {
            listeningMode.session.order = "current";
            listeningMode.session.gapMillis = uiPrefs.listeningGap;
            const scope = viewMode === "tape" ? tapeScope : "memories";
            listeningMode.present(sounds, qsTr("Codex listening sequence"), scope,
                                  viewMode === "tape" && includeGeneratedSources);
            libraryCodex.reportProposal(id, true);
            return;
        }
        const albumId = albumState.createAlbum(proposal.name, sounds.map(asset => asset.id));
        libraryCodex.reportProposal(id, albumId >= 0);
        if (albumId >= 0) {
            setSearchText("");
            selectedFilter = "user-album:" + albumId;
            refilter();
        }
    }

    function openCodex(): void {
        assistantSidebar.mode = 1;
        assistantOpen = true;
    }

    function refineSearch(hint: string): void {
        const query = normalizedSearchText();
        setSearchText(query.length > 0 ? query + " · " + hint : hint);
    }

    function selectFilter(key: string): void {
        selectedFilter = key;
        viewMode = "grid";
        if (key === "revisit" && normalizedSearchText().length > 0) {
            searchText = "";
            semanticSearch.clear();
        }
        refilter();
    }

    function updateListeningState(assetId: string, lastListenedAtMillis: double, resumePositionMillis: double): void {
        const update = asset => asset.id === assetId ? Object.assign({}, asset, {
                lastListenedAtMillis: lastListenedAtMillis,
                resumePositionMillis: resumePositionMillis
            }) : asset;
        if (!fullProjectionLoaded) {
            // Revisit can record a checkpoint while the search corpus is cached.
            if (searchRecords !== null) {
                searchRecords = searchRecords.map(asset => asset.id === assetId
                    ? Object.assign({}, asset, { lastListenedAtMillis: lastListenedAtMillis })
                    : asset);
                if (searchDetail)
                    searchDetail = update(searchDetail);
            } else if (preparingSearchRecords) {
                searchRevision += 1;
                if (searchDetail)
                    searchDetail = update(searchDetail);
            }
            refreshRevisit();
            refilter();
            return;
        }
        allAssets = allAssets.map(update);
        tapeExcludedAssets = tapeExcludedAssets.map(update);
        refreshRevisit();
        if (selectedFilter === "listened")
            refilter();
        else
            filteredAssets = filteredAssets.map(update);
    }

    function setSearchText(text: string): void {
        const previous = normalizedSearchText();
        searchText = text;
        const query = normalizedSearchText();
        if (query.length > 0 && selectedFilter === "revisit")
            selectedFilter = "all";
        refilter();
        if (previous !== query) {
            semanticSearch.clear();
            semanticSearchTimer.restart();
        }
    }

    function setSortMode(mode: string): void {
        sortMode = mode;
        refilter();
    }

    function setPreferredCardWidth(value: real): void {
        preferredCardWidth = Math.round(value);
    }

    function setLikedOnly(enabled: bool): void {
        likedOnly = enabled;
        refilter();
    }

    function setMinimumRating(rating: int): void {
        minimumRating = Math.max(0, Math.min(5, rating));
        refilter();
    }

    function setSpeechOnly(enabled: bool): void {
        speechOnly = enabled;
        refilter();
    }

    function setAnalysisFilter(filter: string): void {
        analysisFilter = analysisFilter === filter ? "all" : filter;
        refilter();
    }

    function clearAllFilters(): void {
        likedOnly = false;
        minimumRating = 0;
        speechOnly = false;
        analysisFilter = "all";
        advancedFilterState.clear();
    }

    function retryAnalysis(asset: var): void {
        if (asset === null)
            return;
        const retried = backend.retryAnalysis(asset.id);
        processingRecipeNotice = retried ? qsTr("Analysis restarted. Completed stages were kept.") : qsTr("This analysis stage could not be restarted.");
        processingRecipeNoticePopup.open();
        processingRecipeNoticeTimer.restart();
        Qt.callLater(refreshAnalysisStatuses);
    }

    function retryFailedAnalysis(): void {
        const retried = backend.retryFailedAnalysis();
        processingRecipeNotice = retried > 0 ? qsTr("%1 analysis job(s) restarted. Completed stages were kept.").arg(retried) : qsTr("No manually recoverable analysis was found.");
        processingRecipeNoticePopup.open();
        processingRecipeNoticeTimer.restart();
        Qt.callLater(refreshAnalysisStatuses);
    }

    function updateAffinity(asset: var, liked: bool, rating: int): void {
        if (asset === null) {
            return;
        }
        backend.setAssetAffinity(asset.id, liked, rating);
    }

    function createAlbum(name: string, memberIds: var): void {
        const albumId = albumState.createAlbum(name, memberIds);
        if (albumId >= 0) {
            selectedFilter = "user-album:" + albumId;
            refilter();
        }
    }

    function renameAlbum(albumId: var, name: string): void {
        albumState.renameAlbum(albumId, name);
    }

    function deleteAlbum(albumId: var): void {
        if (albumState.deleteAlbum(albumId) && selectedFilter === "user-album:" + albumId) {
            selectedFilter = "all";
            refilter();
        }
    }

    function saveSuggestedAlbum(album: var, name: string): void {
        createAlbum(name, album.memberIds);
    }

    function setAlbumMembership(asset: var, album: var, included: bool): void {
        if (asset === null)
            return;
        albumState.setMembership(album.id, asset.id, included);
    }

    function openAsset(asset: var): void {
        selectAssetOnly(asset);
        viewMode = "focus";
    }

    function debugOpenNewAlbumDialog(): void {
        librarySidebar.beginCreate([]);
    }

    function debugCreateAlbum(name: string): void {
        const members = selectedAsset !== null ? [selectedAsset.id] : [];
        createAlbum(name, members);
    }

    function openBatchExport(): void {
        if (ensureFullProjection())
            refilter();
        batchExportDialog.present();
    }

    function debugOpenSoundTape(): void {
        selectedFilter = "all";
        if (viewMode === "tape")
            refilter();
        else
            viewMode = "tape";
    }

    function debugPlaySoundTape(): void {
        debugOpenSoundTape();
        Qt.callLater(() => {
            if (soundTape.entries.length > 0)
                soundTape.startIndex(0, 0);
        });
    }

    function debugBatchExport(destination: url, format: string): void {
        if (ensureFullProjection())
            refilter();
        batchExportDialog.destination = destination;
        batchExportDialog.selectedFormat = format;
        batchExporter.start(filteredAssets, destination, format);
    }

    Connections {
        target: backend
        function onAssetsChanged(): void {
            workspace.refreshAssets();
        }
        function onJobsChanged(): void {
            workspace.refreshAnalysisStatuses();
        }
        function onProcessingRecipesChanged(): void {
            workspace.refreshProcessingRecipes();
        }
        function onListeningStateChanged(id: string, lastListenedAtMillis: double, resumePositionMillis: double): void {
            workspace.updateListeningState(id, lastListenedAtMillis, resumePositionMillis);
        }
    }

    Connections {
        target: semanticSearch
        function onResultsChanged(): void {
            if (semanticSearch.resultsQuery === workspace.normalizedSearchText()) {
                workspace.refilter();
            }
        }
    }

    Connections {
        target: libraryLookup
        function onRecordsReady(revision: int, recordsJson: string): void {
            if (!workspace.preparingSearchRecords || revision !== workspace.searchRevision)
                return;
            if (recordsJson)
                workspace.searchRecords = JSON.parse(recordsJson);
            else
                workspace.ensureFullProjection();
            if (workspace.searchStatusesDirty) {
                workspace.searchStatusesDirty = false;
                Qt.callLater(workspace.refreshAnalysisStatuses);
            }
            workspace.refilter();
        }
        function onMatchesChanged(): void {
            if (libraryLookup.resultsQuery === workspace.normalizedSearchText())
                workspace.refilter();
        }
        function onCloudChanged(): void {
            if (!libraryLookup.cloudStatus)
                workspace.refilter();
        }
    }

    Connections {
        target: libraryAssistant
        function onResultsChanged(): void { Qt.callLater(workspace.refilter); }
    }

    Connections {
        target: uiPrefs
        function onLocalSearchAssistChanged(): void { workspace.refilter(); }
    }

    Timer {
        id: semanticSearchTimer
        interval: 320
        repeat: false
        onTriggered: {
            const query = workspace.normalizedSearchText();
            if (query.length === 0)
                semanticSearch.clear();
            else
                semanticSearch.request(query);
        }
    }

    Connections {
        target: advancedFilterState
        function onFiltersChanged(): void {
            workspace.refilter();
        }
    }

    Connections {
        target: albumState
        function onAlbumsRefreshed(): void {
            workspace.reconcileAlbumFilter();
            workspace.refreshRevisit();
            workspace.refilter();
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 0

            AudioLibrarySidebar {
                id: librarySidebar

                Layout.preferredWidth: 228
                Layout.minimumWidth: 212
                Layout.fillHeight: true
                assets: workspace.allAssets
                collectionCounts: workspace.fullProjectionLoaded ? null : (revisitState.navigation?.counts ?? null)
                userAlbums: albumState.userAlbums
                suggestedAlbums: albumState.suggestedAlbums
                selectedFilter: workspace.selectedFilter
                revisitCount: revisitState.visibleAssetCount
                albumError: albumState.errorMessage
                onFilterRequested: key => workspace.selectFilter(key)
                onManageLibraryRequested: workspace.openLibraryRequested()
                onCreateAlbumRequested: function (name, memberIds) {
                    workspace.createAlbum(name, memberIds);
                }
                onRenameAlbumRequested: function (albumId, name) {
                    workspace.renameAlbum(albumId, name);
                }
                onDeleteAlbumRequested: albumId => workspace.deleteAlbum(albumId)
                onSaveSuggestedAlbumRequested: function (album, name) {
                    workspace.saveSuggestedAlbum(album, name);
                }
            }

            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.minimumWidth: 560
                spacing: 0

                SoundPresentationToolbar {
                    Layout.fillWidth: true
                    collectionName: workspace.collectionTitle()
                    visibleCount: workspace.visibleAssetCount
                    viewMode: workspace.viewMode
                    tapeScope: workspace.tapeScope
                    onTapeScopeRequested: scope => workspace.tapeScope = scope
                    cardWidth: workspace.preferredCardWidth
                    searchText: workspace.searchText
                    semanticSearching: workspace.searchBusy
                    assistantOpen: workspace.assistantOpen
                    assistantReviewPending: Boolean(libraryCodex.library.proposal)
                    revisitMode: workspace.revisitActive
                    onSearchRequested: text => workspace.setSearchText(text)
                    onAssistantRequested: {
                        if (!workspace.assistantOpen && libraryCodex.library.proposal)
                            assistantSidebar.mode = 1;
                        workspace.assistantOpen = !workspace.assistantOpen;
                    }
                    onViewModeRequested: mode => workspace.viewMode = mode
                    onCardWidthRequested: width => workspace.setPreferredCardWidth(width)
                    onBatchExportRequested: workspace.openBatchExport()
                    onProcessingRecipesRequested: workspace.presentProcessingRecipes()
                    onProcessingRecipeManagementRequested: workspace.presentProcessingRecipeManager()
                    onProcessingHistoryRequested: workspace.presentProcessingHistory()
                    listeningAvailable: workspace.listeningAvailable
                    onListeningRequested: workspace.openListeningMode()
                    onPassageBookmarksRequested: passageQueues.present()
                }

                Text {
                    Layout.fillWidth: true
                    Layout.leftMargin: 16
                    Layout.rightMargin: 16
                    Layout.topMargin: visible ? 8 : 0
                    visible: workspace.searching && text.length > 0
                    text: {
                        if (libraryLookup.cloudStatus === "route")
                            return qsTr("Enable the Sol 6.2 search route for Echo in Infer Runtime to use cloud expansion.");
                        if (libraryLookup.cloudStatus === "unavailable")
                            return qsTr("Cloud search is unavailable. Local matches are still shown.");
                        if (libraryLookup.cloudStatus === "empty")
                            return qsTr("Cloud AI returned no additional search terms.");
                        if (libraryLookup.failed)
                            return qsTr("The text index could not be read. Filename and label matches are still shown.");
                        if (workspace.assistantCurrent && libraryAssistant.status === "noEvidence")
                            return qsTr("No matching passage could be verified.");
                        return "";
                    }
                    wrapMode: Text.WordWrap
                    color: Theme.textSecondary
                    font.pixelSize: Theme.fontMeta
                }

                StackLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    currentIndex: workspace.revisitActive ? 0 : workspace.viewMode === "grid" ? 1 : workspace.viewMode === "tape" ? 2 : 3

                    RevisitDashboard {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        revisitState: revisitState
                        selectedAsset: workspace.selectedAsset
                        onAssetSelected: function (asset, modifiers) {
                            workspace.activateAsset(asset, modifiers);
                        }
                        onAssetOpened: asset => workspace.openAsset(asset)
                        onAlbumOpened: function (album) {
                            workspace.selectFilter("user-album:" + album.id);
                        }
                    }

                    SoundWall {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        assets: workspace.searching ? workspace.filteredAssets : workspace.browseResults
                        selectedAsset: workspace.selectedAsset
                        selectedAssetIds: soundSelection.selectedIds
                        searchText: workspace.searchText
                        searchEvidence: workspace.searchEvidence
                        searchRunning: workspace.searchBusy
                        incompleteAnalysisCount: workspace.incompleteAnalysisCount
                        preferredCardWidth: workspace.preferredCardWidth
                        density: workspace.cardDensity
                        userAlbums: albumState.userAlbums
                        onAssetSelectionRequested: function (asset, modifiers) {
                            workspace.activateAsset(asset, modifiers);
                        }
                        onAssetOpened: asset => workspace.openAsset(asset)
                        onProcessingRecipeRequested: workspace.presentSelectedProcessingRecipes()
                        onAssemblyRequested: function (assetIds, layout) {
                            workspace.assemblyRequested(assetIds, layout);
                        }
                        onSelectionClearRequested: {
                            soundSelection.collapseToPrimary();
                            if (workspace.preparingSearchRecords)
                                workspace.rememberSearchSelection(true);
                        }
                        onAffinityRequested: function (asset, liked, rating) {
                            workspace.updateAffinity(asset, liked, rating);
                        }
                        onAlbumMembershipRequested: function (asset, album, included) {
                            workspace.setAlbumMembership(asset, album, included);
                        }
                        onCreateAlbumRequested: librarySidebar.beginCreate(workspace.selectedAsset !== null ? [workspace.selectedAsset.id] : [])
                    }

                    SoundTapeView {
                        id: soundTape
                        tapeScope: workspace.tapeScope
                        includeGeneratedSources: workspace.includeGeneratedSources
                        excludedGeneratedCount: workspace.excludedGeneratedCount
                        onIncludeGeneratedRequested: include => workspace.includeGeneratedSources=include

                        Layout.fillHeight: true
                        Layout.fillWidth: true
                        assets: workspace.viewMode === "tape" ? workspace.browseResults : []
                        selectedAsset: workspace.selectedAsset
                        jobStats: workspace.jobStats
                        active: workspace.visible && workspace.viewMode === "tape" && !workspace.revisitActive
                        onAssetSelected: asset => workspace.selectAssetOnly(asset)
                        onAssetOpened: asset => workspace.openAsset(asset)
                        onAssemblyRequested: function (assetIds, layout) {
                            workspace.assemblyRequested(assetIds, layout);
                        }
                    }

                    SoundFocusView {
                        Layout.fillHeight: true
                        Layout.fillWidth: true
                        assets: workspace.viewMode === "focus" ? workspace.browseResults : []
                        selectedAsset: workspace.selectedAsset
                        jobStats: workspace.jobStats
                        userAlbums: albumState.userAlbums
                        onAssetSelected: asset => workspace.selectAssetOnly(asset)
                        onAffinityRequested: function (asset, liked, rating) {
                            workspace.updateAffinity(asset, liked, rating);
                        }
                        onAlbumMembershipRequested: function (asset, album, included) {
                            workspace.setAlbumMembership(asset, album, included);
                        }
                        onCreateAlbumRequested: librarySidebar.beginCreate(workspace.selectedAsset !== null ? [workspace.selectedAsset.id] : [])
                    }
                }
            }

            StackLayout {
                Layout.preferredWidth: 390
                Layout.minimumWidth: 350
                Layout.fillHeight: true
                currentIndex: workspace.assistantOpen ? 1 : 0

                SoundInspector {
                    onOpenProjectRequested: id => workspace.openProjectRequested(id)
                    onRelatedSoundsRequested: id => workspace.relatedSoundsRequested(id)
                    onListeningVersionsRequested: asset => workspace.listeningVersionsRequested(asset)
                    onPassageBookmarkRequested: (asset, at, label) => passageBookmark.present(asset.id, at, label)
                    asset: workspace.selectedAsset
                    searchPassages: workspace.inspectorPassages()
                    jobStats: workspace.jobStats
                    onAffinityRequested: function (asset, liked, rating) {
                        workspace.updateAffinity(asset, liked, rating);
                    }
                    onRetryAnalysisRequested: asset => workspace.retryAnalysis(asset)
                }

                LibraryAssistantSidebar {
                    id: assistantSidebar
                    collection: workspace.collectionTitle()
                    codex: libraryCodex
                    onCloseRequested: workspace.assistantOpen = false
                    pages: [
                        LibrarySearchAssistantPanel {
                            assistantEnabled: uiPrefs.localSearchAssist
                            showSettings: assistantSidebar.settingsOpen
                            query: workspace.normalizedSearchText()
                            status: workspace.assistantCurrent ? libraryAssistant.status : ""
                            activity: workspace.assistantCurrent ? libraryAssistant.activity : []
                            hits: workspace.localAssistantHits()
                            transport: player
                            recordingName: id => workspace.assistantRecordingName(id)
                            cloudAvailable: workspace.searching && workspace.normalizedSearchText().length <= 240
                            cloudEnabled: !workspace.preparingSearchRecords && !libraryLookup.cloudRunning && libraryLookup.cloudStatus !== "ready"
                            onEnableRequested: uiPrefs.localSearchAssist = true
                            onDisableRequested: uiPrefs.localSearchAssist = false
                            onRetryRequested: libraryAssistant.retry()
                            onStopRequested: libraryAssistant.stop()
                            onHintRequested: hint => workspace.refineSearch(hint)
                            onBookmarkRequested: (id, passage) => passageBookmark.present(id, passage.startMillis, passage.text)
                            onRecordingRequested: id => {
                                const asset = workspace.assetForId(id);
                                if (asset) {
                                    workspace.selectAssetOnly(asset);
                                    workspace.assistantOpen = false;
                                }
                            }
                            onCloudRequested: {
                                cloudSearchDialog.query = workspace.normalizedSearchText();
                                cloudSearchDialog.open();
                            }
                        },
                        LibraryCodexPanel {
                            controller: libraryCodex
                            showSettings: assistantSidebar.settingsOpen
                            transport: player
                            recordingName: id => workspace.codexRecordingName(id)
                            onApproveRequested: id => workspace.applyCodexProposal(id)
                            onDismissRequested: id => libraryCodex.takeProposal(id, false)
                            onBookmarkRequested: (id, passage) => passageBookmark.present(id, passage.startMillis, passage.text)
                            onRevealRequested: id => {
                                workspace.setSearchText("");
                                const sound = workspace.assetForId(id);
                                if (sound)
                                    workspace.selectAssetOnly(sound);
                            }
                        }
                    ]
                }
            }
        }

        SoundWallBottomBar {
            Layout.fillWidth: true
            visible: !workspace.revisitActive
            sortMode: workspace.sortMode
            likedOnly: workspace.likedOnly
            minimumRating: workspace.minimumRating
            speechOnly: workspace.speechOnly
            analysisFilter: workspace.analysisFilter
            incompleteAnalysisCount: workspace.incompleteAnalysisCount
            failedAnalysisCount: workspace.failedAnalysisCount
            manualAnalysisCount: workspace.manualAnalysisCount
            filterState: advancedFilterState
            onSortRequested: mode => workspace.setSortMode(mode)
            onLikedFilterRequested: enabled => workspace.setLikedOnly(enabled)
            onRatingFilterRequested: rating => workspace.setMinimumRating(rating)
            onSpeechFilterRequested: enabled => workspace.setSpeechOnly(enabled)
            onAnalysisFilterRequested: filter => workspace.setAnalysisFilter(filter)
            onRetryFailedAnalysisRequested: workspace.retryFailedAnalysis()
            onClearAllFiltersRequested: workspace.clearAllFilters()
        }
    }

    LibraryCloudSearchDialog {
        id: cloudSearchDialog
        onExpansionRequested: query => libraryLookup.expand(query)
    }

    BatchExportDialog {
        id: batchExportDialog
        assets: workspace.filteredAssets
        exporter: batchExporter
        collectionName: workspace.collectionTitle()
    }

    ProcessingRecipeApplyDialog {
        id: processingRecipeApplyDialog

        onRecipeSelected: recipeId => selectedRecipeId = recipeId
        onMergeModeSelected: mode => mergeMode = mode
        onApplyRequested: function (recipeId, mergeMode, targetIds) {
            workspace.applyProcessingRecipe(recipeId, mergeMode, targetIds);
        }
    }

    ProcessingRecipeManagerDialog {
        id: processingRecipeManagerDialog

        onRecipeSelected: recipeId => selectedRecipeId = recipeId
        onRenameRequested: function (recipeId, name) {
            if (backend.renameProcessingRecipe(recipeId, name)) {
                workspace.refreshProcessingRecipeManager(recipeId);
                workspace.processingRecipeNotice = qsTr("Processing recipe renamed.");
            } else {
                workspace.processingRecipeNotice = qsTr("The processing recipe could not be renamed.");
            }
            processingRecipeNoticePopup.open();
            processingRecipeNoticeTimer.restart();
        }
        onUpdateRequested: function (recipeId, componentIds) {
            const revision = backend.updateProcessingRecipe(recipeId, sourceAssetId, componentIds);
            if (revision > 0) {
                workspace.refreshProcessingRecipeManager(recipeId);
                workspace.processingRecipeNotice = qsTr("Processing recipe version %1 added.").arg(revision);
            } else {
                workspace.processingRecipeNotice = qsTr("The processing recipe could not be updated.");
            }
            processingRecipeNoticePopup.open();
            processingRecipeNoticeTimer.restart();
        }
        onArchiveRequested: function (recipeId) {
            if (backend.archiveProcessingRecipe(recipeId)) {
                workspace.refreshProcessingRecipeManager("");
                workspace.processingRecipeNotice = qsTr("Processing recipe archived.");
            } else {
                workspace.processingRecipeNotice = qsTr("The processing recipe could not be archived.");
            }
            processingRecipeNoticePopup.open();
            processingRecipeNoticeTimer.restart();
        }
    }

    ProcessingHistoryDialog {
        id: processingHistoryDialog

        historyModel: workspace.processingHistory
        modelRevision: workspace.processingHistoryModelRevision
        onRevertRequested: batchId => workspace.revertProcessingRecipeBatch(batchId)
    }

    Popup {
        id: processingRecipeNoticePopup

        parent: Overlay.overlay
        x: Math.round((parent.width - width) / 2)
        y: 18
        implicitWidth: Math.min(560, noticeRow.implicitWidth + 28)
        implicitHeight: noticeRow.implicitHeight + 20
        padding: 0
        closePolicy: Popup.NoAutoClose

        background: Rectangle {
            radius: Theme.controlRadius
            color: Theme.panelRaised
            border.width: 1
            border.color: Theme.borderStrong
        }

        contentItem: RowLayout {
            id: noticeRow

            spacing: 10

            Text {
                Layout.fillWidth: true
                text: workspace.processingRecipeNotice
                color: Theme.textPrimary
                font.pixelSize: Theme.fontBody
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
            }

            EchoButton {
                visible: workspace.lastProcessingRecipeBatchId.length > 0
                text: qsTr("Undo batch")
                ghost: true
                onClicked: workspace.revertLastProcessingRecipeApplication()
            }
        }
    }

    Timer {
        id: processingRecipeNoticeTimer
        interval: workspace.lastProcessingRecipeBatchId.length > 0 ? 6000 : 3200
        onTriggered: processingRecipeNoticePopup.close()
    }
}
