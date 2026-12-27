import QtQuick
import QtTest
import EchoDesktop

TestCase {
    id: test
    name: "RevisitState"

    property var requests: []
    property int navigationReads: 0
    readonly property var rows: [
        { id: "default", inMemory: true },
        { id: "continued", inMemory: true },
        { id: "added", inMemory: true },
        { id: "cover", inMemory: true },
        { id: "selected", inMemory: true },
        { id: "source-only", inMemory: false },
        { id: "elsewhere", inMemory: true }
    ]

    QtObject {
        id: catalog
        function revisitSnapshot() {
            return {
                continueListeningAssetIds: ["continued"],
                recentlyAddedAssetIds: ["added", "source-only", "continued"]
            };
        }
        function revisitNavigation(includeScope) {
            test.navigationReads++;
            return { firstAssetId: "default", counts: { all: 6 }, memoryIds: includeScope ? ["elsewhere"] : [] };
        }
        function listSourceAssets(collection, ids) {
            test.requests.push({ collection: collection, ids: ids });
            return test.rows.filter(row => ids.includes(row.id));
        }
    }

    RevisitState {
        id: state
        catalogBackend: catalog
        userAlbums: [{ id: 1, coverAssetId: "cover" }]
    }

    function test_homeRequestsOnlyItsCardsAndCurrentSelection() {
        requests = [];
        navigationReads = 0;
        state.assets = null;
        state.refresh(["selected"], true);
        compare(requests.length, 1);
        compare(requests[0].collection, "explicit");
        compare(requests[0].ids.sort(), ["added", "continued", "cover", "default", "selected", "source-only"]);
        compare(state.homeAssets.map(asset => asset.id), ["default", "continued", "added", "cover", "selected"]);
        compare(state.visibleAssetCount, 2);
        compare(state.albumCards[0].coverAsset.id, "cover");
        compare(state.navigation.counts.all, 6);
        compare(state.navigation.memoryIds, ["elsewhere"]);

        state.assets = rows.filter(row => row.inMemory);
        state.refresh([], false);
        compare(requests.length, 1);
        compare(navigationReads, 1);
        compare(state.homeAssets.length, 0);
        compare(state.recentlyAdded.map(asset => asset.id), ["added", "continued"]);
    }
}
