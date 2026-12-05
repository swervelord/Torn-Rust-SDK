//! Torn helpers: web URL builders and Torn time (TCT) conversions.
//!
//! Torn City Time (TCT) is UTC. Torn timestamps are Unix seconds.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

const WEB: &str = "https://www.torn.com";

/// Player profile page.
pub fn profile_url(user_id: i64) -> String {
    format!("{WEB}/profiles.php?XID={user_id}")
}

/// Attack page for a player.
pub fn attack_url(user_id: i64) -> String {
    format!("{WEB}/loader.php?sid=attack&user2ID={user_id}")
}

/// Faction profile page.
pub fn faction_url(faction_id: i64) -> String {
    format!("{WEB}/factions.php?step=profile&ID={faction_id}")
}

/// Company profile page.
pub fn company_url(company_id: i64) -> String {
    format!("{WEB}/joblist.php#/p=corpinfo&ID={company_id}")
}

/// A player's bazaar.
pub fn bazaar_url(user_id: i64) -> String {
    format!("{WEB}/bazaar.php?userId={user_id}")
}

/// Item market listings for an item.
pub fn item_market_url(item_id: i64) -> String {
    format!("{WEB}/page.php?sid=ItemMarket#/market/view=search&itemID={item_id}")
}

/// Trade page.
pub fn trade_url(trade_id: i64) -> String {
    format!("{WEB}/trade.php#step=view&ID={trade_id}")
}

/// Forum thread.
pub fn forum_thread_url(forum_id: i64, thread_id: i64) -> String {
    format!("{WEB}/forums.php#/p=threads&f={forum_id}&t={thread_id}")
}

/// Property page.
pub fn property_url(property_id: i64) -> String {
    format!("{WEB}/properties.php#/p=propertyinfo&ID={property_id}")
}

/// Compose-message page for a player.
pub fn send_message_url(user_id: i64) -> String {
    format!("{WEB}/messages.php?p=compose&XID={user_id}")
}

/// User search page for a name (URL-encoded).
pub fn user_search_url(name: &str) -> String {
    let mut encoded = String::new();
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    format!("{WEB}/page.php?sid=UserList&searchname={encoded}")
}

/// Converts a Torn timestamp (Unix seconds) to [`SystemTime`].
pub fn from_torn_timestamp(timestamp: i64) -> SystemTime {
    if timestamp >= 0 {
        UNIX_EPOCH + Duration::from_secs(timestamp as u64)
    } else {
        UNIX_EPOCH - Duration::from_secs(timestamp.unsigned_abs())
    }
}

/// Converts a [`SystemTime`] to a Torn timestamp (Unix seconds, truncated).
pub fn to_torn_timestamp(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_secs() as i64,
        Err(error) => -(error.duration().as_secs() as i64),
    }
}

/// Current Torn timestamp.
pub fn tct_now() -> i64 {
    to_torn_timestamp(SystemTime::now())
}

/// Calendar components of a TCT instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TctDateTime {
    /// Year.
    pub year: i64,
    /// Month 1-12.
    pub month: u32,
    /// Day 1-31.
    pub day: u32,
    /// Hour 0-23.
    pub hour: u32,
    /// Minute 0-59.
    pub minute: u32,
    /// Second 0-59.
    pub second: u32,
}

/// Splits a Torn timestamp into TCT (UTC) calendar components.
pub fn tct_datetime(timestamp: i64) -> TctDateTime {
    let days = timestamp.div_euclid(86_400);
    let seconds = timestamp.rem_euclid(86_400) as u32;
    // Civil-from-days (Howard Hinnant), valid for the proleptic Gregorian calendar.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    TctDateTime {
        year,
        month,
        day,
        hour: seconds / 3600,
        minute: seconds % 3600 / 60,
        second: seconds % 60,
    }
}

/// Formats a Torn timestamp the way Torn displays TCT: `HH:MM:SS - DD/MM/YY`.
pub fn format_tct(timestamp: i64) -> String {
    let t = tct_datetime(timestamp);
    format!(
        "{:02}:{:02}:{:02} - {:02}/{:02}/{:02}",
        t.hour,
        t.minute,
        t.second,
        t.day,
        t.month,
        t.year.rem_euclid(100)
    )
}

/// TCT clock string `HH:MM:SS` of a Torn timestamp.
pub fn format_tct_clock(timestamp: i64) -> String {
    let t = tct_datetime(timestamp);
    format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second)
}

/// Torn timestamp of the TCT (UTC) midnight that starts the day of `timestamp`.
pub fn tct_start_of_day(timestamp: i64) -> i64 {
    timestamp.div_euclid(86_400) * 86_400
}

/// Milliseconds from `now_ms` (Unix milliseconds) until the next TCT midnight.
pub fn ms_until_tct_midnight(now_ms: i64) -> i64 {
    (now_ms.div_euclid(86_400_000) + 1) * 86_400_000 - now_ms
}

/// Torn timestamp of the next TCT (UTC) midnight after `timestamp`.
pub fn next_tct_midnight(timestamp: i64) -> i64 {
    (timestamp.div_euclid(86_400) + 1) * 86_400
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_builders() {
        assert_eq!(
            profile_url(3637232),
            "https://www.torn.com/profiles.php?XID=3637232"
        );
        assert!(attack_url(1).ends_with("user2ID=1"));
        assert!(faction_url(9).ends_with("ID=9"));
        assert!(forum_thread_url(2, 3).ends_with("f=2&t=3"));
        assert!(item_market_url(206).contains("itemID=206"));
        assert_eq!(
            send_message_url(7),
            "https://www.torn.com/messages.php?p=compose&XID=7"
        );
        assert_eq!(
            user_search_url("Chedburn Jr"),
            "https://www.torn.com/page.php?sid=UserList&searchname=Chedburn%20Jr"
        );
    }

    #[test]
    fn tct_conversions() {
        assert_eq!(format_tct(0), "00:00:00 - 01/01/70");
        assert_eq!(format_tct(1_700_000_000), "22:13:20 - 14/11/23");
        assert_eq!(next_tct_midnight(1_700_000_000), 1_700_006_400);
        assert_eq!(format_tct_clock(1_700_000_000), "22:13:20");
        assert_eq!(tct_start_of_day(1_700_000_000), 1_699_920_000);
        assert_eq!(tct_start_of_day(-1), -86_400);
        assert_eq!(ms_until_tct_midnight(1_700_000_000_000), 6_400_000);
        assert_eq!(from_torn_timestamp(0), UNIX_EPOCH);
        assert_eq!(to_torn_timestamp(from_torn_timestamp(-5)), -5);
        let time = from_torn_timestamp(1_700_000_000);
        assert_eq!(to_torn_timestamp(time), 1_700_000_000);
        assert_eq!(tct_datetime(951_782_400).month, 2); // 2000-02-29
        assert_eq!(tct_datetime(951_782_400).day, 29);
    }
}
