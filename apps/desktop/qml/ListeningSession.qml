//! Owns one hands-free pass through a snapshot of the library. Only completion
//! of this session's native stream advances it automatically.
import QtQuick
import "SourceDisclosure.js" as Disclosure

Item {
    id: session

    required property var transport
    required property var catalogBackend
    property var candidates: []
    property string scope: "memories"
    property bool includeGenerated: false
    property string order: "newest"
    property int gapMillis: 2000

    readonly property var available: candidates.filter(sound => {
        const end = Math.min(Number(sound.durationMillis), Number(sound.trimEndMillis) || Number(sound.durationMillis));
        return sound.pathStatus === "present" && end > Number(sound.trimStartMillis || 0);
    })
    readonly property var eligible: available.filter(sound => Disclosure.eligible(sound, scope, includeGenerated))
    readonly property var current: index >= 0 && index < queue.length ? queue[index] : null
    readonly property bool playing: phase === "gap" || (phase === "clip" && transport.playing)
    readonly property real position: phase === "clip" && transport.sessionId === streamId ? transport.position : 0

    property var queue: []
    property int index: -1
    property string phase: "ready"
    property double streamId: 0
    property double gapUntil: 0
    property int gapRemaining: 0

    visible: false

    function reset(): void {
        phase = "ready";
        gap.stop();
        if (streamId !== 0 && transport.sessionId === streamId)
            transport.stop();
        streamId = 0;
        index = -1;
        queue = [];
    }

    function start(): void {
        const ordered = eligible.slice();
        if (ordered.length === 0)
            return;
        if (order !== "current") {
            const moment = sound => sound.recordedAtMillis > 0 ? sound.recordedAtMillis : sound.importedAtMillis;
            const direction = order === "oldest" ? 1 : -1;
            ordered.sort((left, right) => direction * (moment(left) - moment(right)));
        }
        queue = ordered;
        // The listening mode takes over the app's existing transport only
        // when the user starts a pass.
        transport.stop();
        startAt(0);
    }

    function startAt(next: int): void {
        if (next < 0 || next >= queue.length)
            return;
        phase = "starting";
        gap.stop();
        if (streamId !== 0 && transport.sessionId === streamId)
            transport.stop();
        streamId = 0;
        index = next;
        const previous = transport.sessionId;
        source.play();
        if (transport.active && transport.sessionId !== previous) {
            streamId = transport.sessionId;
            phase = "clip";
        } else {
            phase = "unavailable";
        }
    }

    function startGap(duration: int): void {
        phase = "gap";
        gapUntil = Date.now() + duration;
        gap.interval = duration;
        gap.restart();
    }

    function toggle(): void {
        if (phase === "ready") {
            start();
        } else if (phase === "clip") {
            transport.togglePause();
        } else if (phase === "gap") {
            gapRemaining = Math.max(0, Math.min(gapMillis, gapUntil - Date.now()));
            gap.stop();
            phase = "gap-paused";
        } else if (phase === "gap-paused") {
            startGap(gapRemaining);
        } else if (phase === "ended") {
            startAt(0);
        } else if (index >= 0) {
            startAt(index);
        }
    }

    SoundPlaybackSource {
        id: source
        asset: session.current
        transport: session.transport
    }

    ListeningProgressTracker {
        asset: session.current
        catalogBackend: session.catalogBackend
        playbackController: session.transport
        active: session.phase === "clip" && session.transport.sessionId === session.streamId
        loadedPath: session.current ? session.current.path : ""
        playbackStartMillis: session.current ? Number(session.current.trimStartMillis || 0) : 0
        playbackEndMillis: session.current ? Number(session.current.trimEndMillis || session.current.durationMillis) : 0
    }

    Timer {
        id: gap
        onTriggered: session.startAt(session.index + 1)
    }

    Connections {
        target: session.transport

        function onPlaybackFinished(id): void {
            if (session.phase !== "clip" || id !== session.streamId)
                return;
            if (session.index + 1 === session.queue.length)
                session.phase = "ended";
            else
                session.startGap(session.gapMillis);
        }

        function onStateChanged(): void {
            if (["clip", "gap", "gap-paused"].includes(session.phase) && session.transport.sessionId !== session.streamId) {
                gap.stop();
                session.streamId = 0;
                session.phase = session.transport.errorText.length > 0 ? "unavailable" : "interrupted";
            }
        }
    }
}
