//! Owns one hands-free pass through a snapshot of the library. Source failures
//! skip a sound. Output interruptions park the queue until explicit resume.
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
    readonly property int previousIndex: {
        let cursor = index - 1;
        while (cursor >= 0 && skipped.includes(cursor))
            cursor -= 1;
        return cursor;
    }
    readonly property bool playing: phase === "gap" || (phase === "clip" && transport.playing)
    readonly property int skippedCount: skipped.length
    readonly property real position: {
        if (phase === "clip" && transport.sessionId === streamId)
            return transport.position;
        if (retryIndex === index && (phase === "unavailable" || phase === "interrupted"))
            return retryPosition;
        return 0;
    }

    property var queue: []
    property int index: -1
    property string phase: "ready"
    property double streamId: 0
    property double gapUntil: 0
    property int gapRemaining: 0
    property int pendingIndex: -1
    property int retryIndex: -1
    property real retryPosition: 0
    property real lastPosition: 0
    property var skipped: []

    visible: false

    function reset(): void {
        phase = "ready";
        gap.stop();
        if (streamId !== 0 && transport.sessionId === streamId)
            transport.stop();
        streamId = 0;
        index = -1;
        queue = [];
        pendingIndex = -1;
        retryIndex = -1;
        skipped = [];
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
        startAt(0, 0);
    }

    function startAt(next: int, resumeMillis: real): void {
        if (next < 0 || next >= queue.length)
            return;
        phase = "starting";
        gap.stop();
        if (streamId !== 0 && transport.sessionId === streamId)
            transport.stop();
        streamId = 0;
        pendingIndex = -1;
        index = next;
        retryIndex = next;
        retryPosition = resumeMillis;
        lastPosition = Math.max(Number(current.trimStartMillis || 0), resumeMillis);
        const previous = transport.sessionId;
        source.play();
        if (transport.active && transport.sessionId !== previous) {
            streamId = transport.sessionId;
            phase = "clip";
            if (resumeMillis > Number(current.trimStartMillis || 0))
                transport.seek(Math.min(resumeMillis, Number(current.trimEndMillis || current.durationMillis) - 1));
            if (skipped.includes(index))
                skipped = skipped.filter(value => value !== index);
        } else if (transport.sourceFailed) {
            skipCurrent();
        } else {
            phase = "unavailable";
        }
    }

    function startGap(next: int, duration: int): void {
        if (next >= queue.length) {
            pendingIndex = -1;
            phase = "ended";
            return;
        }
        pendingIndex = next;
        phase = "gap";
        gapUntil = Date.now() + duration;
        gap.interval = duration;
        gap.restart();
    }

    function skipCurrent(): void {
        if (!skipped.includes(index))
            skipped = skipped.concat([index]);
        startGap(index + 1, 0);
    }

    function previous(): void {
        startAt(previousIndex, 0);
    }

    function next(): void {
        startAt(index + 1, 0);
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
            startGap(pendingIndex, gapRemaining);
        } else if (phase === "ended") {
            skipped = [];
            startAt(0, 0);
        } else if (retryIndex >= 0) {
            startAt(retryIndex, retryPosition);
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
        onTriggered: session.startAt(session.pendingIndex, 0)
    }

    Connections {
        target: session.transport

        function onPlaybackFinished(id): void {
            if (session.phase !== "clip" || id !== session.streamId)
                return;
            session.startGap(session.index + 1, session.gapMillis);
        }

        function onPositionChanged(): void {
            if (session.phase === "clip" && session.transport.sessionId === session.streamId)
                session.lastPosition = session.transport.position;
        }

        function onStateChanged(): void {
            if (["clip", "gap", "gap-paused"].includes(session.phase) && session.transport.sessionId !== session.streamId) {
                gap.stop();
                const inClip = session.phase === "clip";
                const hasFailure = session.transport.errorText.length > 0;
                session.streamId = 0;
                if (inClip && session.transport.sourceFailed) {
                    session.skipCurrent();
                    return;
                }
                session.retryIndex = inClip ? session.index : session.pendingIndex;
                session.retryPosition = inClip ? (hasFailure ? Math.max(session.lastPosition, session.transport.failedPosition) : session.lastPosition) : 0;
                session.phase = hasFailure ? "unavailable" : "interrupted";
            }
        }
    }
}
