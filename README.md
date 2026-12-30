# Audio Stream App

Stream system audio from a Windows desktop to an iOS app over a low-latency TCP connection. Connection is established by scanning a QR code shown by the desktop app.

## Structure

- `desktop/` — Rust (egui) desktop app, captures system audio via WASAPI loopback, streams PCM over TCP.
- `ios/` — SwiftUI iOS app, receives and plays streamed audio. Built as unsigned IPA via GitHub Actions.
- `.github/workflows/build-ipa.yml` — builds unsigned IPA on macos-15 runner.

## Build the desktop app (Windows)

Requires Rust toolchain (https://rustup.rs).

```sh
cd desktop
cargo build --release
# exe: target/release/audio-stream-desktop.exe
```

## Build the iOS IPA

1. Push this repo to GitHub.
2. GitHub Actions builds the unsigned IPA automatically on push to `main`.
3. Download the `AudioStreamApp-unsigned-ipa` artifact.
4. Re-sign with Sideloadly / AltStore before installing on device.

## Usage

1. Run `audio-stream-desktop.exe` on Windows (same LAN as iPhone).
2. Click "Start Streaming" — a QR code with connection info is shown.
3. Open the iOS app, tap "Scan QR Code", scan the desktop's QR.
4. Audio plays on the iPhone.

## Audio format

PCM 48 kHz, 16-bit, stereo, 20 ms chunks (~3840 bytes) over TCP with TCP_NODELAY.

## Notes

- Desktop and iPhone must be on the same LAN; firewall must allow TCP port 7878.
- Unsigned IPA must be re-signed before install.
- System audio capture uses WASAPI loopback (Windows only).
