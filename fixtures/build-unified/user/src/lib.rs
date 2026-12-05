//! A user of `build-unified-core`, whose tests turn on the library's
//! `testing` feature.

/// Twice the library's answer.
pub fn twice() -> u32 {
    build_unified_core::answer() * 2
}

#[cfg(test)]
mod tests {
    #[test]
    fn doubles_the_answer() {
        assert_eq!(super::twice(), 84);
    }
}
