//! Secret redaction helpers.
//!
//! API keys and proxy credentials must never appear in any `Debug`/`Display` output, error
//! message, log line, hook payload or report. Every public type that holds a key formats it
//! through [`key_hint`](crate::redact::key_hint), which shows at most `***` followed by the
//! last four characters.

/// Returns a redacted hint for an API key: `***` plus at most the last four characters.
///
/// Keys of eight characters or fewer are fully masked (`***`) so short test keys never leak
/// more than half of their value. An empty key renders as `<empty>`.
pub fn key_hint(secret: &str) -> String {
    if secret.is_empty() {
        return "<empty>".to_string();
    }
    let chars: Vec<char> = secret.chars().collect();
    if chars.len() <= 8 {
        return "***".to_string();
    }
    let suffix: String = chars[chars.len() - 4..].iter().collect();
    format!("***{suffix}")
}

/// Redacts `key=` query values and `user:pass@` URL userinfo from free-form text.
pub fn redact_text(message: &str) -> String {
    let mut sanitized = String::with_capacity(message.len());
    let mut remaining = message;

    while let Some(start) = remaining.find("key=") {
        let (prefix, with_key) = remaining.split_at(start);
        sanitized.push_str(prefix);
        sanitized.push_str("key=");

        let value = &with_key[4..];
        let value_len = value
            .find(['&', '"', '\'', ' ', ')'])
            .unwrap_or(value.len());
        sanitized.push_str("***");
        remaining = &value[value_len..];
    }

    sanitized.push_str(remaining);
    redact_url_userinfo(&sanitized)
}

/// Redacts `user:pass@` segments from URLs embedded in text.
/// Matches `<scheme>://[^@\s]+@` and replaces the userinfo with `***`.
pub fn redact_url_userinfo(message: &str) -> String {
    let mut out = String::with_capacity(message.len());
    let mut remaining = message;

    while let Some(sep) = remaining.find("://") {
        let after_scheme_start = sep + 3;
        let after_scheme = &remaining[after_scheme_start..];
        // Userinfo ends at the first '@' before any URL terminator.
        let at_offset = after_scheme.find('@');
        let term_offset = after_scheme.find(['/', '?', '#', ' ', '"', '\'', ')']);
        match (at_offset, term_offset) {
            (Some(at), term) if term.is_none_or(|t| at < t) => {
                out.push_str(&remaining[..after_scheme_start]);
                out.push_str("***@");
                remaining = &after_scheme[at + 1..];
            }
            _ => {
                out.push_str(&remaining[..after_scheme_start]);
                remaining = after_scheme;
            }
        }
    }

    out.push_str(remaining);
    out
}

/// Copy of a caller query/filter map with any `key` entry redacted: used by every
/// `Debug` impl over caller-supplied query maps.
pub fn redacted_query(
    query: &std::collections::BTreeMap<String, String>,
) -> std::collections::BTreeMap<String, String> {
    query
        .iter()
        .map(|(name, value)| {
            if name.eq_ignore_ascii_case("key") {
                (name.clone(), key_hint(value))
            } else {
                (name.clone(), redact_text(value))
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_hint_shows_at_most_last_four_chars() {
        assert_eq!(key_hint(""), "<empty>");
        assert_eq!(key_hint("abc"), "***");
        assert_eq!(key_hint("abcdefgh"), "***");
        assert_eq!(key_hint("SECRETKEY1234567"), "***4567");
    }

    #[test]
    fn redact_text_removes_query_keys_and_userinfo() {
        let raw = "failed https://u:pw@proxy.example:8080 for https://api.torn.com/user?key=secret123&x=1";
        let out = redact_text(raw);
        assert!(!out.contains("secret123"));
        assert!(!out.contains("u:pw"));
        assert!(out.contains("key=***&x=1"));
        assert!(out.contains("https://***@proxy.example:8080"));
    }
}
