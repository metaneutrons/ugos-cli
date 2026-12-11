//! Operations that check their input and read the result back.
//!
//! The endpoint wrappers in [`crate::api`] send what they are given. UGOS
//! often answers success and changes nothing, or deletes more than the caller
//! thought, so `ugos-cli` and `ugos-mcp` both go through these instead: the
//! same checks, the same read-back, the same refusals.

/// Return a refusal with a formatted message.
macro_rules! refuse {
    ($($arg:tt)*) => {
        return Err($crate::error::UgosError::Refused(format!($($arg)*)))
    };
}

pub mod access;
pub mod certificate;
pub mod dockerimages;
pub mod dockerimport;
pub mod dockernet;
pub mod dockernetcheck;
pub mod dockerstream;
pub mod dockerterm;
pub mod dockerupdates;
pub mod dockerview;
pub mod fileserver;
pub mod hw;
pub mod logcenter;
pub mod net;
pub mod otp;
pub mod policy;
pub mod recycle;
pub mod san;
pub mod shares;
pub mod update;
pub mod users;
pub mod versions;
