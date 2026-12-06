//! SAX-like, streaming, event-driven JSON parser, for Rust.
//!
//! **saxson** is a family of parsers (C, Go, .NET, Python, Ruby, Rust,
//! and Zig) that report JSON as a stream of events, without building a
//! document tree and without writing JSON.
//!
//! This crate is currently a 0.0.0 stake-out: it reserves the name and
//! the project structure. No parsing API exists yet; the only public
//! items are the version identification below.
//!
//! ```
//! assert_eq!("0.0.0", saxson::version_string());
//! ```

// lib.rs : saxson.Rust


// /////////////////////////////////////////////////////////
// crate-level feature definitions


// /////////////////////////////////////////////////////////
// crate-level feature discrimination


// /////////////////////////////////////////////////////////
// imports


/// Major component of [`version`].
pub const VERSION_MAJOR : u32 = 0;

/// Minor component of [`version`].
pub const VERSION_MINOR : u32 = 0;

/// Patch component of [`version`].
pub const VERSION_PATCH : u32 = 0;

/// Release-status byte of [`version`].
///
/// `0x00` is pre-alpha. The layout matches **saxson** `SAXSON_VER`: bits
/// 24-31 major, 16-23 minor, 8-15 patch, and 0-7 release status.
pub const VERSION_RELSTATUS : u32 = 0x00;

/// Crate version, SemVer.
pub const VERSION : &str = "0.0.0";

/// Packed **saxson** version, in the `SAXSON_VER` layout.
///
/// ```
/// assert_eq!(0x0000_0000, saxson::version());
/// assert_eq!(saxson::VERSION, saxson::version_string());
/// ```
pub const fn version() -> u32 {
    (VERSION_MAJOR << 24) | (VERSION_MINOR << 16) | (VERSION_PATCH << 8) | VERSION_RELSTATUS
}

/// Version string.
///
/// This is [`VERSION`].
pub const fn version_string() -> &'static str {
    VERSION
}


#[cfg(test)]
mod tests {
    #![allow(non_snake_case)]


    #[test]
    fn TEST_VERSION() {
        assert_eq!("0.0.0", crate::VERSION);
        assert_eq!(crate::VERSION, crate::version_string());
        assert_eq!(crate::VERSION, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn TEST_VERSION_PACKED() {
        assert_eq!(0, crate::VERSION_MAJOR);
        assert_eq!(0, crate::VERSION_MINOR);
        assert_eq!(0, crate::VERSION_PATCH);
        assert_eq!(0x00, crate::VERSION_RELSTATUS);
        assert_eq!(0x0000_0000, crate::version());
    }
}

// ///////////////////////////// end of file //////////////////////////// //
