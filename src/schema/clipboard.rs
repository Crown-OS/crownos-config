//! The clipboard manager: how much of what was copied outlives the app that
//! copied it.
//!
//! The consumer is [crownos-clipboard], which reads this file at startup.
//!
//! [crownos-clipboard]: https://github.com/crown-os/crownos-clipboard

crate::section! {
    pub struct Clipboard in "clipboard", keys ClipboardKey {
        /// How many past copies to remember. Zero keeps only the current one.
        pub history_size as HistorySize: u32 = 50,

        /// The largest copy kept, in MiB, counting every format it was offered
        /// in. Anything bigger still pastes while its app is running but is
        /// neither remembered nor kept alive after it exits.
        pub max_entry_mib as MaxEntryMib: u32 = 16,

        /// Memory budget for retained clipboard payloads across history, in MiB,
        /// counting each unique payload once across formats and entries. This
        /// caps retained payload bytes rather than total process RSS (which also
        /// includes MIME metadata, container overhead, and allocator caching).
        /// Older copies are dropped first to stay within this limit; a single
        /// copy larger than this budget is not kept in history, though it still
        /// stays alive as the current clipboard while within `max_entry_mib`.
        /// Zero keeps only the current copy.
        pub max_history_mib as MaxHistoryMib: u32 = 64,

        /// Also keep the primary selection (middle-click paste) alive after
        /// its app exits. Off by default: it changes on every text highlight.
        pub persist_primary as PersistPrimary: bool = false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_documented_limits() {
        let clipboard = Clipboard::default();
        assert_eq!(clipboard.history_size, 50);
        assert_eq!(clipboard.max_entry_mib, 16);
        assert_eq!(clipboard.max_history_mib, 64);
        assert!(!clipboard.persist_primary);
    }

    #[test]
    fn a_file_without_max_history_mib_keeps_the_default() {
        let clipboard: Clipboard = crate::parser::options()
            .from_str("(history_size: 25, max_entry_mib: 8)")
            .expect("parse partial clipboard section");
        assert_eq!(clipboard.history_size, 25);
        assert_eq!(clipboard.max_entry_mib, 8);
        assert_eq!(clipboard.max_history_mib, 64);
        assert!(!clipboard.persist_primary);
    }

    #[test]
    fn max_history_mib_accepts_zero_and_custom_values() {
        let zero: Clipboard = crate::parser::options()
            .from_str("(max_history_mib: 0)")
            .expect("parse zero max_history_mib");
        assert_eq!(zero.max_history_mib, 0);

        let custom: Clipboard = crate::parser::options()
            .from_str("(max_history_mib: 128)")
            .expect("parse custom max_history_mib");
        assert_eq!(custom.max_history_mib, 128);
    }
}
