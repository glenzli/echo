import QtQuick
import QtTest
import EchoDesktop

Item {
    id: fixture
    width: 740
    height: 560
    QtObject {
        id: backend
        function libraryFileFilter() { return "Sound files (*.wav *.wave)"; }
        function isWaveProject(file) { return String(file).endsWith(".wave"); }
    }
    QtObject {
        id: waveLibrary
        function recentEditingCopies(offset) { return []; }
    }
    QtObject {
        id: waveCollection
        property bool busy: false
        property var paths: []
        function collect(files, memory, sources, copy) { paths = files; }
    }
    QtObject {
        id: waveListening
        property bool busy: false
        property var paths: []
        signal stateChanged()
        function projects() { return []; }
        function render(file, memory, keep, sources, copy) {
            verifyRoute(memory, keep);
            paths = paths.concat(String(file));
            busy = true;
            stateChanged();
            Qt.callLater(() => { busy = false; stateChanged(); });
        }
        function verifyRoute(memory, keep) { tests.verify(memory && keep); }
    }
    QtObject {
        id: audioStreamImport
        property bool busy: false
        property bool choosing: false
        property var streams: []
        property string sourceName: ""
        property string errorText: ""
        signal filesReady(var files)
        signal stateChanged()
        function inspect(files) { Qt.callLater(() => filesReady(files)); }
        function cancel() {}
    }
    LibraryImport { id: intake }

    TestCase {
        id: tests
        name: "LibraryImport"
        when: windowShown
        function test_mixed_import_uses_one_review_and_preserves_selected_order() {
            intake.reviewFiles(["file:///one.wav", "file:///two.wave", "file:///three.wave"]);
            const dialog = findChild(intake, "libraryImportReview");
            verify(dialog !== null);
            tryCompare(dialog, "opened", true);
            intake.submit();
            tryCompare(waveCollection, "paths", ["file:///one.wav"]);
            tryCompare(waveListening, "paths", ["file:///two.wave", "file:///three.wave"]);
            tryCompare(intake, "available", true);
        }
    }
}
