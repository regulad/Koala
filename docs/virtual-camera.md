# The virtual camera

The iPhone's camera reaches Windows apps as a camera of Windows' own: a Media
Foundation virtual camera (Windows 11, build 22000 on), named after the
iPhone, "Parker's iPhone", and there while the iPhone is connected, as a Mac
has it (Parker, 2026-11-21). DirectShow apps see " (Windows Virtual
Camera)" after the name: Windows adds that. The tray makes it while "Stream
camera" is on, its default.

```text
iPhone ──HEVC over RTP, LLW──▶ Koala (decode.rs: HEVC to NV12)
                                 │ writes each picture
                                 ▼
         shared memory, Global\Koala.Camera.2.<SID>.iphone   (win-vcam: frames)
                                 │ reads the latest
                                 ▼
 Windows' camera service (Frame Server, LocalService, session 0)
   └─ koala_vcam_source.dll: win-vcam-source, as Koala's  (koala-vcam-source)
                                 │
                                 ▼
                     apps: Camera, browsers, OBS, …
```

## The pieces

The camera itself, its shared memory and its media source, is win-vcam-rs's
(`regulad/win-vcam-rs`, at the commit `Cargo.toml` takes), whose AGENTS.md
says how it works, how a source is installed, what was tried, and what's
open. Koala's two crates give it Koala's own: `koala-vcam` its class
(`koala_vcam::IDENTITY`, the one Koala has always registered) and its one
camera (`koala_vcam::FORMAT`), and `koala-vcam-source` the DLL that exports
the source, with Koala's diagnostics.

- **Decoding** (`crates/koala/src/decode.rs`): Windows' HEVC decoder (Media
  Foundation; Microsoft's HEVC Video Extensions), on the GPU where it takes a
  Direct3D 11 device; else FFmpeg's `hevc`. "Force software decoding" in the
  tray's Options, or `koala guest --software-decode`, takes FFmpeg's
  (`crates/koala/src/settings.rs`). The two give the same pictures, bit for
  bit, as H.265 requires; the tests hold them to it.
- **The feed** (`crates/koala/src/vcam.rs`): each session's camera stream,
  decoded on a thread of its own from its one keyframe, whether or not an
  app is watching, and written to the shared memory once an app has started
  the camera. While no picture comes (the iPhone paused, trials 39–41), it
  tells the camera every half second that it's still there, so the camera
  holds the last picture until the session ends; an app that opens the
  camera meanwhile gets that picture.
- **The camera** (`koala_vcam::start`): win-vcam's `VirtualCamera`, made
  for the current user, for as long as Koala runs. Koala also tells its
  source, among the camera's attributes, whether its user allows diagnostics
  (`koala_vcam::DIAGNOSTICS_ALLOWED`).
  - **With the connection:** the tray makes it as an iPhone pairs, before
    the session's camera stream starts, named after the iPhone (its name is
    fixed when it's made), and removes it when the connection ends: apps
    with it open lose it, as they would a webcam unplugged. The console's
    `--vcam` makes one for the whole run, called "iPhone".
  - **The name travels only from the iPhone to Koala**, in its pairing
    information. It stays on this computer, in Windows' list of cameras,
    where any app may read it. Koala's diagnostics leave names out.
  - **"Stream camera"**, in the tray's Options: off, there's no camera, and
    sessions don't ask the iPhone for its camera.
- **The media source's log** is `koala-vcam.log`, in the camera service's
  temporary directory
  (`C:\Windows\ServiceProfiles\LocalService\AppData\Local\Temp`, which takes
  Administrator rights to read).

## Installing it

For development and trials, `tools/vcam.ps1`, elevated, copies the DLL to
`%ProgramData%\Koala` and registers it; Koala's package (`koala-msi`)
installs and registers it in `C:\Program Files\Koala`. The DLL links the
Visual C++ runtime in (`crates/koala-vcam-source/build.rs`), as
win-vcam-source's documentation says a source's DLL must.

## Tried (2026-11-21)

The camera's own trials, when its code was Koala's, are in win-vcam-rs's
AGENTS.md ("What was tried"): the source in-process, `koala vcam --replay
trial26.mkv` through FFmpeg's DirectShow input, Koala killed, the Camera
app, and trial 30, which crashed Windows. Koala's own:

- **The decoders:** 1,687 pictures of trial 29's recording, the same from
  both. Windows' on the GPU (an AMD Radeon 8060S) decoded 249 a second,
  FFmpeg's 219: about eight times the camera's rate either way.
- **Trial 31, live (`koala guest --vcam`):** the iPhone's session through the
  camera. 1,678 pictures decoded on the GPU and fed to it, and FFmpeg's
  DirectShow grab took them, a dim room, for the session's length.
- **Trial 30's AWDL link** collapsed (96% of the video lost, from 10 Mbit/s
  with none) after Windows froze; it wasn't the crash's cause. Koala's trials
  since have run with WSL off (`AGENTS.md`).
- **The source's diagnostics** (`crates/koala-vcam-source/src/diagnostics.rs`;
  PLAN.md, "Diagnostics"): a trial build, with an event of its own on
  starting, under `koala vcam` with `DO_NOT_TRACK=0`, opened by FFmpeg.
  - Two events reached `koala-vcam`, with no user, no address, and
    `server_name` `koala-vcam-source`: one from the camera service, in
    session 0, and one from Koala's own process. Starting the camera loads
    the DLL there too, and a source is made in it; the source's log then
    goes to the user's `%TEMP%`.
  - The camera service then served FFmpeg as before: 92 pictures in 4 s,
    none failed.

## Open

The camera's open questions (other formats, other apps) are win-vcam-rs's.

- **Lost packets:** the iPhone sends one keyframe a session, so a picture
  lost spoils those after it until the end. An RTCP PLI or FIR is untried.
