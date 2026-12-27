import QtQuick
import QtTest
import EchoDesktop

Item {
    width: 720
    height: 460

    QtObject {
        id: fakeTransport
        property bool active: false
        property bool playing: false
        property double sessionId: 0
        property string path: ""
        property double position: -1
        function play(source) {
            path = source;
            active = true;
            playing = true;
            sessionId++;
        }
        function seek(millis) { position = millis; }
        function togglePause() { playing = !playing; }
    }

    SoundSearchResults {
        id: results
        width: parent.width
        height: 160
        assets: [{id: "meeting", path: "/fixture/review.wav", soundCaption: "Release review",
                  durationMillis: 2700000, recordedAtMillis: 12345}]
        evidence: ({meeting: {evidence: "transcript", snippet: "We will postpone the rollout."}})
        selectedAssetIds: ["meeting"]
    }

    SoundSearchPassages {
        id: excerpts
        anchors.top: results.bottom
        width: 320
        passages: [{text: "We will postpone the rollout.", startMillis: 1423460,
                    originalPath: "/fixture/original.wav"}]
        transport: fakeTransport
        formatPosition: millis => "23:43"
    }

    SignalSpy { id: selection; target: results; signalName: "selectionRequested" }
    TestCase {
        name: "LibrarySearch"
        when: windowShown

        function test_search_results_keep_selection_modifiers() {
            tryVerify(() => results.itemAtIndex(0) !== null);
            mouseClick(results.itemAtIndex(0), 30, 25, Qt.LeftButton, Qt.ControlModifier);
            compare(selection.count, 1);
            compare(selection.signalArguments[0][0].id, "meeting");
            compare(selection.signalArguments[0][1], Qt.ControlModifier);
        }

        function test_timed_audition_uses_the_original_path_then_seeks() {
            const button = findChild(excerpts, "auditionSearchPassage");
            verify(button !== null && button.enabled);
            mouseClick(button);
            compare(fakeTransport.path, "/fixture/original.wav");
            compare(fakeTransport.position, 1423460);
            mouseClick(button);
            compare(fakeTransport.playing, false);
            compare(fakeTransport.sessionId, 1);
            excerpts.passages = [{text: "Unavailable original.", startMillis: 1430710, originalPath: ""}];
            tryVerify(() => !findChild(excerpts, "auditionSearchPassage")?.enabled);
            compare(fakeTransport.sessionId, 1);
        }
    }
}
