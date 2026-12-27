import QtQuick
import QtTest
import EchoDesktop

Item {
    width: 800
    height: 600

    QtObject {
        id: fakePlayer
        signal stateChanged()
        signal playbackFinished(double sessionId)
        signal playbackFinalPosition(double sessionId, int sourceMillis)
        property double sessionId: 0
        property int serial: 0
        property bool active: false
        property bool playing: false
        property int position: 0
        property string errorText: ""
        property bool sourceFailed: false
        property real failedPosition: 0
        property string path: ""
        property int trimStart: 0
        property var passage: null

        function playPassage(file, start, end, stamp) {
            passage = [file, start, end, stamp];
            playAdjusted(file, start);
        }

        function playAdjusted(file, start) {
            path = file;
            trimStart = start;
            if (file.endsWith("/unreadable.wav")) {
                sourceFailed = true;
                errorText = "File unavailable";
                stateChanged();
                return;
            }
            sourceFailed = false;
            errorText = "";
            sessionId = ++serial;
            position = start;
            active = true;
            playing = true;
            stateChanged();
        }

        function stop() {
            errorText = "";
            sourceFailed = false;
            sessionId = 0;
            active = false;
            playing = false;
            stateChanged();
        }

        function finish() {
            active = false;
            playing = false;
            stateChanged();
            playbackFinished(sessionId);
        }

        function togglePause() {
            playing = !playing;
            stateChanged();
        }

        function seek(millis) { position = millis; }

        function loseOutput(millis) {
            failedPosition = millis;
            errorText = "Output unavailable";
            sourceFailed = false;
            active = false;
            playing = false;
            sessionId = 0;
            stateChanged();
        }
    }

    QtObject {
        id: fakeStore
        property var saved: []
        readonly property var latest: saved[saved.length - 1]
        function checkpoint(queue, bookmark, position) {
            saved = [...saved, [queue, bookmark, position]];
            return true;
        }
    }

    ListeningMode {
        id: mode
        transport: fakePlayer
        catalogBackend: null
        passageStore: fakeStore
    }

    TestCase {
        name: "ListeningMode"
        when: windowShown

        function sound(id, recorded, imported, pathStatus, generated) {
            return {
                id, path: "/test/" + id + ".wav", pathStatus,
                durationMillis: 200, trimStartMillis: 10, trimEndMillis: 190,
                recordedAtMillis: recorded, importedAtMillis: imported,
                hasGeneratedSource: generated
            };
        }

        function start(sounds, order, gap) {
            mode.session.order = order;
            mode.session.gapMillis = gap;
            mode.present(sounds, "Test collection", "memories", false);
            tryCompare(mode, "opened", true);
            const button = findChild(mode.contentItem, "listeningPlayPause");
            verify(button !== null);
            mouseClick(button);
            compare(mode.session.phase, "clip");
        }

        function cleanup() {
            mode.close();
            tryCompare(mode, "opened", false);
            fakePlayer.stop();
            fakeStore.saved = [];
        }

        function test_space_starts_from_default_focus() {
            const first = sound("first", 1000, 5000, "present", false);
            mode.present([first], "Test collection", "memories", false);
            tryCompare(mode, "opened", true);
            compare(mode.session.phase, "ready");
            keyClick(Qt.Key_Space);
            compare(mode.session.phase, "clip");
            compare(mode.session.current.id, "first");
        }

        function test_bookmarks_use_saved_order_and_native_ranges() {
            const later = Object.assign(sound("later", 2300, 4000, "present", false), {
                trimStartMillis: 35, trimEndMillis: 87, fileStamp: "later-stamp"
            });
            const earlier = Object.assign(sound("earlier", 1500, 4000, "present", false), {
                trimStartMillis: 17, trimEndMillis: 99, fileStamp: "earlier-stamp"
            });
            mode.presentPassages([later, earlier], "Saved queue", 1, 0, 0, null);
            tryCompare(mode.session, "phase", "clip");
            compare(mode.unavailablePassages, 1);
            compare(fakePlayer.passage, ["/test/later.wav", 35, 87, "later-stamp"]);
            fakePlayer.finish();
            tryCompare(mode.session, "index", 1);
            compare(fakePlayer.passage, ["/test/earlier.wav", 17, 99, "earlier-stamp"]);
            fakePlayer.finish();
            compare(mode.session.phase, "ended");
        }

        function test_saved_queue_resumes_by_bookmark_and_survives_transport_takeover() {
            const a = Object.assign(sound("same", 1000, 5000, "present", false), {bookmarkId: 3, fileStamp: "test"});
            const b = Object.assign({}, a, {bookmarkId: 5});
            mode.presentPassages([a, b], "Saved queue", 0, 0, 12, {bookmarkId: 5, sourceMillis: 62});
            tryCompare(mode.session, "phase", "clip");
            compare(mode.session.index, 1);
            compare(fakePlayer.passage, ["/test/same.wav", 62, 190, "test"]);
            fakePlayer.seek(71);
            keyClick(Qt.Key_Space);
            compare(fakeStore.latest, [12, 5, 71]);
            keyClick(Qt.Key_Space);
            fakePlayer.seek(95);
            const priorStream = fakePlayer.sessionId;
            fakePlayer.playbackFinalPosition(priorStream, 98);
            fakePlayer.playAdjusted("/other.wav", 0);
            compare(mode.session.phase, "interrupted");
            compare(fakeStore.latest, [12, 5, 98]);
            fakePlayer.playbackFinished(priorStream);
            compare(mode.session.phase, "interrupted");
            keyClick(Qt.Key_Space);
            compare(fakePlayer.passage, ["/test/same.wav", 98, 190, "test"]);
            fakePlayer.finish();
            compare(fakeStore.latest, [12, 0, 0]);
        }

        function test_closing_in_gap_saves_the_next_bookmark() {
            const a = Object.assign(sound("first", 1000, 5000, "present", false), {bookmarkId: 4, fileStamp: "a"});
            const b = Object.assign(sound("later", 2000, 5000, "present", false), {bookmarkId: 6, fileStamp: "b"});
            mode.presentPassages([a, b], "Saved queue", 0, 1000, 18, null);
            tryCompare(mode.session, "phase", "clip");
            fakePlayer.finish();
            compare(mode.session.phase, "gap");
            mode.close();
            tryCompare(mode, "opened", false);
            compare(fakeStore.latest, [18, 6, 10]);
        }
        function test_chronological_snapshot() {
            const first = sound("first", 1000, 4000, "present", false);
            const middle = sound("middle", 0, 2000, "present", false);
            const last = sound("last", 3000, 4000, "present", false);
            const generated = sound("generated", 5000, 4000, "present", true);
            const missing = sound("missing", 5000, 4000, "missing", false);
            start([first, generated, missing, last, middle], "newest", 0);
            compare(mode.session.queue.map(value => value.id), ["last", "middle", "first"]);
            compare(fakePlayer.trimStart, 10);
            mode.session.candidates = [];
            fakePlayer.playbackFinished(fakePlayer.sessionId + 1);
            compare(mode.session.index, 0);

            fakePlayer.finish();
            tryCompare(mode.session, "index", 1);
            fakePlayer.finish();
            tryCompare(mode.session, "index", 2);
            fakePlayer.finish();
            compare(mode.session.phase, "ended");
            compare(fakePlayer.active, false);
        }

        function test_pause_between_sounds_and_close() {
            const old = sound("old", 1000, 5000, "present", false);
            const recent = sound("recent", 2000, 5000, "present", false);
            start([recent, old], "oldest", 120);
            compare(mode.session.current.id, "old");
            keyClick(Qt.Key_Space);
            compare(fakePlayer.playing, false);
            keyClick(Qt.Key_Space);
            compare(fakePlayer.playing, true);
            fakePlayer.finish();
            keyClick(Qt.Key_Space);
            compare(mode.session.phase, "gap-paused");
            wait(150);
            compare(mode.session.index, 0);
            keyClick(Qt.Key_Space);
            tryCompare(mode.session, "index", 1);
            keyClick(Qt.Key_Left);
            compare(mode.session.index, 0);
            keyClick(Qt.Key_Escape);
            tryCompare(mode, "opened", false);
            compare(fakePlayer.active, false);
        }

        function test_replaced_stream_cannot_advance_or_be_stopped() {
            const first = sound("first", 1000, 5000, "present", false);
            const last = sound("last", 3000, 5000, "present", false);
            start([first, last], "current", 0);
            compare(mode.session.current.id, "first");
            const played = fakePlayer.sessionId;
            fakePlayer.playAdjusted("/other.wav", 0);
            compare(mode.session.phase, "interrupted");
            fakePlayer.playbackFinished(played);
            compare(mode.session.index, 0);
            mode.close();
            tryCompare(mode, "opened", false);
            compare(fakePlayer.path, "/other.wav");
            compare(fakePlayer.active, true);
        }

        function test_unreadable_source_skips_and_output_failure_parks() {
            const first = sound("first", 1000, 5000, "present", false);
            const unreadable = sound("unreadable", 1500, 5000, "present", false);
            const last = sound("last", 2000, 5000, "present", false);
            start([first, unreadable, last], "current", 0);
            fakePlayer.finish();
            tryCompare(mode.session, "index", 2);
            compare(mode.session.skipped, [1]);
            fakePlayer.loseOutput(70);
            compare(mode.session.phase, "unavailable");
            compare(mode.session.position, 70);
            wait(50);
            compare(mode.session.current.id, "last");
            keyClick(Qt.Key_Space);
            compare(mode.session.phase, "clip");
            compare(fakePlayer.position, 70);
            keyClick(Qt.Key_Left);
            compare(mode.session.current.id, "first");
        }

        function test_output_change_in_gap_resumes_next_sound() {
            const first = sound("first", 1000, 5000, "present", false);
            const last = sound("last", 2000, 5000, "present", false);
            start([first, last], "current", 120);
            fakePlayer.finish();
            compare(mode.session.phase, "gap");
            fakePlayer.loseOutput(189);
            compare(mode.session.phase, "unavailable");
            wait(150);
            compare(mode.session.current.id, "first");
            keyClick(Qt.Key_Space);
            compare(mode.session.current.id, "last");
            compare(fakePlayer.position, 10);
        }
    }
}
