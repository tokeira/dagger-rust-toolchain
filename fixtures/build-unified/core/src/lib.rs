//! A library with a lint error in the code that its `testing` feature leaves
//! out. The tests of `build-unified-user` turn the feature on. A build of
//! every target, as clippy's lane runs, compiles the library with it, and
//! clippy passes. A build of the libraries alone compiles the library
//! without it, and clippy finds the error: an unneeded `return`.

/// The answer, as the library gives it to its users.
#[cfg(not(feature = "testing"))]
pub fn answer() -> u32 {
    return 42;
}

/// The answer, as the library gives it to the tests of its users.
#[cfg(feature = "testing")]
pub fn answer() -> u32 {
    42
}
