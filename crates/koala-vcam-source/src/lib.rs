//! `koala_vcam_source.dll`: the media source of Koala's virtual camera
//! (`docs/virtual-camera.md`), win-vcam-rs's `win-vcam-source` exported
//! under Koala's class ([`koala_vcam::IDENTITY`]), with Koala's diagnostics
//! ([`diagnostics`]).
//!
//! Windows' camera service, the Frame Server, loads it when an app opens
//! the camera Koala makes (and its monitor loads it when Koala makes it), as
//! LocalService in session 0. Koala's own process loads it too, and makes a
//! source, as it starts the camera (2026-11-21: its log was then in the
//! user's temporary directory). Its log is `koala-vcam.log`, in the
//! process's temporary directory. `regsvr32` registers it, under
//! `HKEY_LOCAL_MACHINE` (the service reads no user's classes):
//! Administrator rights, once. Its link is `build.rs`'s.

mod diagnostics;

use win_vcam_source::App;

static APP: App =
    App { activated: diagnostics::camera, error: diagnostics::error, ..App::new(koala_vcam::IDENTITY, "koala-vcam") };

win_vcam_source::export!(APP);
