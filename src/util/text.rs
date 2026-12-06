use unicode_normalization::UnicodeNormalization;

/// Composes accents into single characters (NFC), so names typed on any OS compare equal.
pub fn nfc(text: &str) -> String {
    text.nfc().collect()
}
