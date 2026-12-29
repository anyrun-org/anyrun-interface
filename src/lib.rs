use abi_stable::{
    declare_root_module_statics, library::RootModule, package_version_strings, sabi_types::VersionStrings, std_types::{ROption, RString, RVec}, StableAbi
};
use serde::{Deserialize, Serialize};
pub use abi_stable;

#[repr(C)]
#[derive(StableAbi, Debug)]
#[sabi(kind(Prefix(prefix_ref = PluginRef)))]
#[sabi(missing_field(panic))]
pub struct Plugin {
    pub init: extern "C" fn(RString),
    pub info: extern "C" fn() -> PluginInfo,
    pub get_matches: extern "C" fn(RString) -> RVec<Match>,
    pub handle_selection: extern "C" fn(Selection) -> HandleResult,
}

/// Info of the plugin. Used for the main UI
#[repr(C)]
#[derive(StableAbi, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginInfo {
    pub name: RString,
    /// The icon name from the icon theme in use
    pub icon: RString,
}

/// Represents a match from a plugin
///
/// The `title` and `description` support pango markup when `use_pango` is set to true.
/// Refer to [Pango Markup](https://docs.gtk.org/Pango/pango_markup.html) for how to use pango markup.
#[repr(C)]
#[derive(StableAbi, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Match {
    pub title: RString,
    pub description: ROption<RString>,
    /// Whether the title and description should be interpreted as pango markup.
    pub use_pango: bool,
    /// The icon name from the icon theme in use
    pub icon: ROption<RString>,
    /// For runners to differentiate between the matches. Not required.
    pub id: ROption<u64>,
}

/// Represents a selection made by a user.
///
/// A value of type `Selection` is given to the `handler` function of
/// a plugin to indicate the choice a user has made and which action
/// they would like to perform.
#[repr(C)]
#[derive(StableAbi, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Selection {
    /// The user selected the given `Match` value and requested the
    /// primary action to be performed.  For example, open the named
    /// application.
    Primary(Match),
    /// Similar to `Primary` except the user requested a secondary
    /// action be performed.  For example, copy the name of the
    /// application to the clipboard.
    Secondary(Match),
}

/// Indicates the source of items to display in the user interface.
#[repr(C)]
#[derive(StableAbi, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemSource {
    /// Display items from any available plugin.
    Any,
    /// Restrict the item list to only those produced by the active
    /// plugin.
    Exclusive,
}

/// Indicates what to do with the `input` on display refresh.
#[repr(C)]
#[derive(StableAbi, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputState {
    /// Leave the existing input intact.
    Keep,
    /// Delete all existing input.
    Clear,
    /// Replace the input with the given value.
    Replace(RString),
}

/// For determining how anyrun should proceed after the plugin has handled a match selection
#[repr(C)]
#[derive(StableAbi, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HandleResult {
    /// Shut down the program
    Close,
    /// Refresh the items. Useful if the runner wants to alter results in place.
    Refresh(ItemSource, InputState),
    /// Copy the content, due to how copying works it must be done like this.
    Copy(RVec<u8>),
    /// Output the content to stdout, printing to stdout has issues in plugins.
    Stdout(RVec<u8>),
}

impl RootModule for PluginRef {
    declare_root_module_statics! {PluginRef}

    const BASE_NAME: &'static str = "anyrun_plugin";
    const NAME: &'static str = "anyrun_plugin";
    const VERSION_STRINGS: VersionStrings = package_version_strings!();
}
