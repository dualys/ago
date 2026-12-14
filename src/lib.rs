//// Functions to convert seconds into human-readable "time ago" strings.
/// Converts a duration in seconds into a human-readable "time ago" string.
///
/// # Examples
///
/// ```rust
/// use crate::ago;
/// assert_eq!(ago(120), "2 minutes ago");
/// ```
pub fn ago(seconds: u64) -> String {
    if seconds < 60 {
        format!("{} seconds ago", seconds)
    } else if seconds < 3600 {
        format!("{} minutes ago", seconds / 60)
    } else if seconds < 86400 {
        format!("{} hours ago", seconds / 3600)
    } else if seconds < 604800 {
        format!("{} days ago", seconds / 86400)
    } else if seconds < 2419200 {
        format!("{} weeks ago", seconds / 604800)
    } else if seconds < 31536000 {
        format!("{} months ago", seconds / 2419200)
    } else if seconds < 63072000 {
        format!("{} years ago", seconds / 31536000)
    } else {
        format!("{} years ago", seconds / 31536000)
    }
}

/// Converts a duration in seconds into a human-readable "time ago" string using short units.
///
/// # Examples
///
/// ```rust
/// use crate::ago_small;
/// assert_eq!(ago_small(120), "2 min ago");
/// ```
pub fn ago_small(seconds: u64) -> String {
    if seconds < 60 {
        format!("{} sec ago", seconds)
    } else if seconds < 3600 {
        format!("{} min ago", seconds / 60)
    } else if seconds < 86400 {
        format!("{} h ago", seconds / 3600)
    } else if seconds < 604800 {
        format!("{} d ago", seconds / 86400)
    } else if seconds < 2419200 {
        format!("{} w ago", seconds / 604800)
    } else if seconds < 31536000 {
        format!("{} mo ago", seconds / 2419200)
    } else if seconds < 63072000 {
        format!("{} y ago", seconds / 31536000)
    } else {
        format!("{} y ago", seconds / 31536000)
    }
}

pub mod tests {
    #[test]
    pub fn test_ago() {
        use crate::ago;
        assert_eq!(ago(30), "30 seconds ago");
        assert_eq!(ago(120), "2 minutes ago");
        assert_eq!(ago(7200), "2 hours ago");
        assert_eq!(ago(172800), "2 days ago");
        assert_eq!(ago(1209600), "2 weeks ago");
        assert_eq!(ago(4838400), "2 months ago");
        assert_eq!(ago(63072000), "2 years ago");
    }
    #[test]
    pub fn test_ago_small() {
        use crate::ago_small;
        assert_eq!(ago_small(30), "30 sec ago");
        assert_eq!(ago_small(120), "2 min ago");
        assert_eq!(ago_small(7200), "2 h ago");
        assert_eq!(ago_small(172800), "2 d ago");
        assert_eq!(ago_small(1209600), "2 w ago");
        assert_eq!(ago_small(4838400), "2 mo ago");
        assert_eq!(ago_small(63072000), "2 y ago");
    }
}
