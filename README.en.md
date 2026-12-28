# Echo

[阅读中文版](README.md)

Echo is a local-first audio library. Organize local recordings, audio assets, and Wave projects; search descriptions, tags, or transcripts and listen from the matching passage. Keep originals, your corrections, listening history, and traceable listening versions on your device.

![Echo shows meeting search results, a waveform, and a playable transcript passage](docs/screenshots/library-search.en.png)

*Echo Alpha 1 running with synthesized meeting recordings.*

## Download

[Echo 0.1.0 Alpha 1](https://github.com/glenzli/echo/releases/tag/v0.1.0-alpha.1) is available for Apple silicon Macs running macOS 26 or later. Open the DMG and drag Echo to Applications. The app bundles Qt and FFmpeg. This ad-hoc-signed Alpha ships ahead of Apple notarization. The release includes checksums, third-party licenses, and corresponding source information.

This release prepares search results and opens advanced filters faster in large libraries. When you save a listening position in Revisit, the recording appears under Recently listened when you return to search.

## Collect and revisit

- **Memory and Materials** accept local recordings, folders, and saved Wave projects. Choose audio tracks when importing a multi-track media file. Organize sounds with collections, tags, ratings, likes, and combined filters. Processing versions and source relationships stay with the sound.
- **Revisit** brings together recently added sounds, recent listening, unfinished recordings, and memories from this date. The library manager lists missing original paths. A passage bookmark can also be reconnected to its recording after a content check.
- **Listening mode** plays a collection, search result, or selection in date order or the current order, with a configurable pause between sounds. Open it with `⌘⇧L`, use Space to play or pause, use the arrow keys to change sounds, or press Esc to close. Bookmark ranges in original recordings and save them to reusable queues that can resume.
- **Versions and sources** keep track of related sounds, where they came from, which versions you heard, and what you corrected. Echo deduplicates by content and retains source disclosures.

## Find a recording

Search filenames, tags, descriptions, and transcripts. The main memory library shows local index hits while it prepares the remaining matches and ranking. Collections and filters limit the search scope. Look for a meeting topic, a set of keywords, or a remembered phrase. Search handles some English spelling errors, changes in word order, and common Chinese and English meeting terms. A transcript match includes an excerpt you can audition at the corresponding place in the original recording.

- **Infer Runtime** provides optional on-device transcription, timing, sound descriptions, and indexing. Available features depend on the configured models. Enable the search assistant to let Echo try alternative terms and verify passages locally when initial evidence is weak. You can correct titles, tags, and transcript text.
- **Cloud expansion** asks for confirmation for each search and uses the authorized search route in Infer Runtime. Only the confirmed search text is sent. Echo uses the suggested terms to search its local library.
- **The Codex sidebar** uses the Codex account signed in on this Mac after you enable it. Ask Codex to find recordings, arrange a listening order, or prepare a collection, and review proposals before applying them. Codex receives the instructions you send and anonymous tool receipts. Audio, transcripts, recording names, and file paths stay in Echo.

## Work with Wave

Select a sound in Memory or Materials and open it in the locally installed Wave editor. You can send multiple sounds to Wave as a sequence or as layers. Echo keeps the originals and prepares a separate project for editing. **Settings → Wave** discovers an installation automatically and also lets you choose an app or executable. [Wave](https://github.com/glenzli/wave)

After editing, import finished audio or collect a saved `.wave` project. Automatic listening renders require a compatible Wave development build; the public Alpha 1 package does not provide the background listening renderer. You can also export audio from Wave and import it into Echo. When Wave renders listening audio in the background, Echo tracks pending renders, listening editions, and the default edition, and keeps a previous completed edition playable while a new one renders. From **Listening versions**, you can choose the default, retry, or finish the current version as audio. **Related sounds** opens links between source recordings and returned versions. Wave can open legacy `.echo` projects and save them as `.wave`.

## Build and run from source

Echo uses Qt, Rust, and C++ for its desktop stack. The documented build below was validated on Apple silicon with macOS 27.0.1 and Qt 6.11.2. General build prerequisites include CMake 3.28 or later, Ninja, Python 3, `pkg-config`, FFmpeg development libraries, Rustup, and Qt 6.11 with Quick, Multimedia, Concurrent, and LinguistTools. On macOS, Xcode Command Line Tools are also required. The repository pins Rust in `rust-toolchain.toml`. Set `CMAKE_PREFIX_PATH` to your Qt installation if CMake needs help finding it.

```sh
git clone https://github.com/glenzli/echo.git
cd echo
./scripts/build_and_promote_debug.sh
./scripts/run_debug.sh
```

Echo opens a local development library. Pass separate catalog and cache paths to the launch script for an isolated library. Import, waveforms, browsing, playback, and search over existing indexes work without Infer Runtime. For new transcripts or descriptions, configure the corresponding capabilities in **Settings → Infer Runtime**. Keep backups of important recordings while using the development preview. [Desktop build and validation](apps/desktop/README.md) · [Infer Runtime](https://github.com/glenzli/infer-runtime)

## Project documentation

- [Product design and milestones](ROADMAP.md)
- [Desktop app and compatibility engine](apps/desktop/README.md)
- [CLI inspection, import, and headless editing](apps/echo-cli/README.md)
- [Rust/C++ audio bridge](crates/echo-bridge/README.md) · [Desktop service boundary](crates/echo-desktop-bridge/README.md)
- [Third-party sources and licenses](THIRD_PARTY_NOTICES.md)

Echo is licensed under the MIT License. [License](LICENSE)
