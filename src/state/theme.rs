//! The persisted theme choice. The palette itself lives in
//! [`crate::state::color`], and the live tokens in [`crate::ui::theme`].

use serde::{Deserialize, Serialize};

/// The active color theme, persisted in the config and restored on launch.
/// Defaults to [`SelectedTheme::Dark`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SelectedTheme {
    #[default]
    Dark,
    Light,
}
