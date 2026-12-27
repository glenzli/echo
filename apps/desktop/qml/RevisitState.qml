//! Revisit's bounded desktop projection. Catalog owns admission and ordering;
//! this owner resolves those identities and album covers, loading just those
//! cards while the full Library projection is still deferred.

import QtQuick

QtObject {
    id: state

    required property var catalogBackend
    property var assets: null
    property var userAlbums: []
    property var homeAssets: []
    property var navigation: null

    property var continueListening: []
    property var recentlyListened: []
    property var onThisDay: []
    property var recentlyAdded: []
    property var albumCards: []
    property int revision: 0

    readonly property int visibleAssetCount: uniqueVisibleAssetCount()

    function uniqueVisibleAssetCount(): int {
        const identities = {};
        for (const section of [continueListening, recentlyListened, onThisDay, recentlyAdded]) {
            for (const asset of section)
                identities[asset.id] = true;
        }
        return Object.keys(identities).length;
    }

    function resolve(ids: var, byId: var): var {
        const resolved = [];
        for (const id of ids || []) {
            if (byId[id] !== undefined)
                resolved.push(byId[id]);
        }
        return resolved;
    }

    function refresh(selectedIds: var, includeScope: bool): void {
        const snapshot = catalogBackend.revisitSnapshot();
        const albums = userAlbums.slice(0, 8);
        if (assets === null) {
            navigation = catalogBackend.revisitNavigation(includeScope);
            const ids = new Set([
                ...(snapshot.continueListeningAssetIds || []),
                ...(snapshot.recentlyListenedAssetIds || []),
                ...(snapshot.onThisDayAssetIds || []),
                ...(snapshot.recentlyAddedAssetIds || []),
                ...albums.map(album => album.coverAssetId),
                ...(selectedIds || []),
                navigation.firstAssetId
            ].filter(id => !!id));
            const rows = ids.size > 0 ? catalogBackend.listSourceAssets("explicit", Array.from(ids)) : [];
            homeAssets = (rows || []).filter(asset => asset.inMemory);
        } else {
            homeAssets = [];
            navigation = null;
        }
        const byId = Object.create(null);
        for (const asset of assets ?? homeAssets)
            byId[asset.id] = asset;

        continueListening = resolve(snapshot.continueListeningAssetIds || [], byId);
        recentlyListened = resolve(snapshot.recentlyListenedAssetIds || [], byId);
        onThisDay = resolve(snapshot.onThisDayAssetIds || [], byId);
        recentlyAdded = resolve(snapshot.recentlyAddedAssetIds || [], byId);

        const projectedAlbums = [];
        for (const album of albums) {
            projectedAlbums.push(Object.assign({}, album, {
                coverAsset: byId[album.coverAssetId] || null
            }));
        }
        albumCards = projectedAlbums;
        revision += 1;
    }
}
