//! Koala's virtual camera, Koala's side (`docs/virtual-camera.md`), on
//! win-vcam-rs's `win-vcam`: the camera's identity, which the media source
//! (`koala-vcam-source`, the DLL Windows' camera service loads) shares, and
//! making Koala's one camera ([`start`]) and naming its shared memory
//! ([`names`]).

use win_vcam::{Camera, Format, Identity, frames::Names};
pub use win_vcam::{THREADING_MODEL, VirtualCamera, frames};
use windows::core::GUID;

/// Koala's media source: its COM class, as Koala has always registered it,
/// its name, as its registration gives it (the DLL's own, `regsvr32`, and
/// the installer's, `koala-msi`), and the namespace of its shared memory.
pub const IDENTITY: Identity = Identity {
    clsid: GUID::from_u128(0x08227305_3597_4cca_b439_905a2395c9ef),
    name: "Koala's virtual camera",
    namespace: "Koala.Camera",
};

/// The camera's attribute that says its user allows diagnostics: a UINT32,
/// 1 when Koala's environment has no `DO_NOT_TRACK`, which the camera
/// service, where the media source runs, can't see. Absent or 0, the
/// source sends none.
pub const DIAGNOSTICS_ALLOWED: GUID = GUID::from_u128(0x725640fe_a871_43ec_8506_cb20f0b1e908);

/// The camera's name where there's no iPhone's to give it: apps list a
/// camera by the name it's made with, and Koala's tray makes it as an
/// iPhone pairs, named after it, as a Mac does (Parker, 2026-11-21).
/// DirectShow apps see " (Windows Virtual Camera)" after it: Windows adds
/// that.
pub const DEFAULT_NAME: &str = "iPhone";

/// The camera's ID among Koala's cameras, which names its shared memory:
/// Koala has one.
pub const ID: &str = "iphone";

/// The camera's pictures: 1920x1080, 30 a second. Koala's own are fitted to
/// it, centered on black where they're smaller.
pub const FORMAT: Format = Format { width: 1920, height: 1080, rate: (30, 1) };

/// Makes the camera, called `name`, and starts it, its source allowed
/// diagnostics if `diagnostics` ([`DIAGNOSTICS_ALLOWED`]). Fails where
/// Windows is older than Windows 11, where the media source isn't
/// registered, or where the user doesn't allow apps the camera.
pub fn start(name: &str, diagnostics: bool) -> Result<VirtualCamera, String> {
    let camera = Camera { name, id: ID, format: FORMAT };
    VirtualCamera::start(&IDENTITY, &camera, move |attributes| unsafe {
        attributes.SetUINT32(&DIAGNOSTICS_ALLOWED, diagnostics.into())
    })
}

/// The names of the user `sid`'s camera's shared memory.
pub fn names(sid: &str) -> Result<Names, String> {
    Names::new(&IDENTITY, sid, ID)
}
