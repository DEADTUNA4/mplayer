# MPlayer

A lightweight Rust desktop music discovery client. This repository is the start of a provider-based music app, with Deezer catalog search as the first integration.

## Current status

- Native desktop UI built with Rust and egui.
- Search Deezer's track catalog.
- Display track, artist, album and duration metadata.
- Open a track in the official Deezer service.
- Provider code is isolated in `src/deezer.rs` so additional providers can be added later.

**This is an MVP, not a complete Aeri clone yet.** It does not currently provide in-app full-track playback, accounts, playlists, library sync, lyrics or downloads.

Deezer has stated that it will close its developer portal and discontinue unauthenticated public API access in January 2027. Its public API does not provide a supported full-track playback interface for individual third-party apps. The Deezer integration is therefore intentionally limited to catalog discovery and links to the official player. See the [Deezer community announcement](https://en.deezercommunity.com/features-feedback-44/permission-to-use-deezer-30-second-previews-in-a-music-quiz-game-app-not-video-83699).

## Build

Install Rust from https://rustup.rs/, then run:

```sh
cargo run --release
```

On Linux, you may need the system packages required by eframe/egui's windowing backend (for example, build-essential and the X11/Wayland development libraries).

## Architecture

Each music service should implement a common provider interface as the app grows. Keep catalog search, account linking and playback capabilities separate: a provider may support metadata without granting third-party playback.

Planned providers:
- Deezer: catalog search and official service links.
- Spotify: future integration, subject to Spotify's developer and playback requirements.

## License

GPL-3.0-or-later.
