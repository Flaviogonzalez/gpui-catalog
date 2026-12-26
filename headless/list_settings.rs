// Copied from gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) and trimmed.
#![allow(clippy::all)]

use serde::{Deserialize, Serialize};

/// Global settings for list presentation behavior.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ListSettings {
    /// Whether list items use the active highlight style by default.
    pub active_highlight: bool,
}

impl Default for ListSettings {
    fn default() -> Self {
        Self {
            active_highlight: true,
        }
    }
}
