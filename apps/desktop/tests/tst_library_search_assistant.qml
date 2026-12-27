import QtQuick
import QtTest
import EchoDesktop

Item {
    width: 430
    height: 720

    QtObject {
        id: fakeTransport
        property bool active: false
        property bool playing: false
        property double sessionId: 0
        property string path: ""
        property double position: -1
        function play(source) { path = source; active = true; playing = true; sessionId++; }
        function seek(millis) { position = millis; }
        function togglePause() { playing = !playing; }
    }

    LibrarySearchAssistantPanel {
        id: panel
        anchors.fill: parent
        assistantEnabled: false
        query: "When was the rollback discussed?"
        status: ""
        collection: "Memory library"
        hits: []
        activity: []
        transport: fakeTransport
        recordingName: id => "Release review"
        onEnableRequested: assistantEnabled = true
    }

    SignalSpy { id: hintSpy; target: panel; signalName: "hintRequested" }

    TestCase {
        name: "LibrarySearchAssistant"
        when: windowShown

        function test_enable_followup_and_play_verified_excerpt() {
            const enable = findChild(panel, "enableLocalSearchAssistant");
            verify(enable && enable.visible);
            verify(!findChild(panel, "assistantSearchHint").visible);
            mouseClick(enable);
            tryCompare(panel, "assistantEnabled", true);
            const hint = findChild(panel, "assistantSearchHint");
            hint.text = "Last week's release review";
            mouseClick(findChild(panel, "assistantSendHint"));
            compare(hintSpy.count, 1);
            compare(hintSpy.signalArguments[0][0], "Last week's release review");
            compare(hint.text, "");

            panel.status = "found";
            panel.activity = [{terms: ["rollback"], checked: 1}];
            panel.hits = [{id: "release", text: "Verify rollback before launch.",
                           originalPath: "/fixture/original.wav", startMillis: 22740}];
            tryVerify(() => findChild(panel, "auditionSearchPassage") !== null);
            mouseClick(findChild(panel, "auditionSearchPassage"));
            compare(fakeTransport.path, "/fixture/original.wav");
            compare(fakeTransport.position, 22740);
        }
    }
}
