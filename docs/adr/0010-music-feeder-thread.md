# 10. A feeder thread refills streamed music

Date: 2026-12-10

## Status

Accepted.

## Context

File-streamed `music` is decoded a piece at a time. raylib needs
`UpdateMusicStream` called often enough to refill the stream's buffers
before they play out. nekomata called it once per frame from the session
loop.

Issue #45: on Hyprland, a window on a hidden workspace gets one frame
callback a second. The vsync'd `EndDrawing` blocks, so the main loop ran
once a second and the music cut out and came back in a loop. A capture of
the game's output (a looping sine tone on a private null sink, window on
a hidden special workspace) showed 41% silence and 8 dropouts in 8 s. A
tagged log showed refills exactly 1000 ms apart. Synth audio stayed clean
in the same run, because it already runs on the audio thread (ADR 0002).

We considered three fixes:

- **Bigger stream buffers.** A 48000-frame buffer removed the gaps. But it
  only hides stalls shorter than the buffer, and another compositor could
  stop frame callbacks to hidden windows completely.
- **Decoding inside the audio callback.** This follows ADR 0002. But
  raylib's decoders allocate and seek, which breaks the callback's
  real-time rules.
- **A feeder thread** that calls `UpdateMusicStream` off the main loop.

## Decision

On desktop, `MusicLibrary` starts a feeder thread that refills the
playing track every 10 ms. Elsewhere the session loop still refills
once per frame. It also does so on desktop if the thread fails to start.

- Web has no threads.
- Android relies on music starving while the app is off screen: raylib's
  loop blocks there, and the music stops by itself
  (`android::background`). A feeder thread would keep it playing in the
  background.

- The thread and the library share a mutex holding a copy of the playing
  track's `ffi::Music`. Every raylib call `MusicLibrary` makes on a track
  holds that mutex. raylib's own audio lock is not enough:
  `StopMusicStream` rewinds the decoder that `UpdateMusicStream` reads,
  without taking it.
- Starting or stopping a track updates the shared copy while holding the
  mutex. Dropping the library clears the copy before the tracks unload,
  so the thread never touches an unloaded stream.
- The thread holds only a weak reference to the mutex. It exits once the
  library is dropped, for example on a music hot reload.

## Consequences

- On desktop, music keeps playing through any main-loop stall: a hidden
  window, a long frame, a blocking load. On web and Android it still
  depends on the frame rate.
- Moving Android to the feeder would first need the background pause to
  pause music explicitly.
- A paused stream (pause menu) still pauses. `UpdateMusicStream` returns
  early for a stream that isn't playing.
- Each loaded music library costs one mostly-sleeping thread.
- Checking this by hand needs a compositor that throttles hidden windows.
  No unit test reaches an audio device. The unit test covers only the
  thread's lifetime.
