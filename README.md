# ago

A simple lib to display time ago from seconds.

## Examples

```rust
use ago::{ago,algo_small};

assert_eq!(ago(30), "30 seconds ago");
assert_eq!(ago(120), "2 minutes ago");
assert_eq!(ago(7200), "2 hours ago");
assert_eq!(ago(172800), "2 days ago");
assert_eq!(ago(1209600), "2 weeks ago");
assert_eq!(ago(4838400), "2 months ago");
assert_eq!(ago(63072000), "2 years ago");

assert_eq!(ago_small(30), "30 sec ago");
assert_eq!(ago_small(120), "2 min ago");
assert_eq!(ago_small(7200), "2 h ago");
assert_eq!(ago_small(172800), "2 d ago");
assert_eq!(ago_small(1209600), "2 w ago");
assert_eq!(ago_small(4838400), "2 mo ago");
assert_eq!(ago_small(63072000), "2 y ago");
```
