//! The shared shape of CrownOS settings.
//!
//! Every app in the desktop reads and writes the same types from the same
//! files, so the settings panel, the status bar and a shell script all agree
//! on what `~/.config/crownos/sound.ron` means. Each type carries the section name it
//! belongs to:
//!
//! ```ignore
//! use crownos_config::schema::Sound;
//!
//! let sound: Sound = crownos_config::load(Sound::SECTION); // ~/.config/crownos/sound.ron
//! ```
//!
//! Adding a field to one of these structs is backwards compatible for readers
//! of *newer* files only if the field has a default; prefer extending a struct
//! over introducing a parallel one, and remember that a value which fails to
//! parse silently falls back to [`Default`].
//!
//! # Keys
//!
//! Each struct is declared with [`section!`](crate::section), which also emits
//! a [`Key`](crate::Key) type per field and an enum listing them all — that is
//! what [`subscribe_key`](crate::subscribe_key) takes instead of a section
//! string plus a field name.
//!
//! The key enums are re-exported here (`AppearanceKey`, `SoundKey`, ...) but
//! the per-field key types are not: `Enabled` exists in three sections, so they
//! stay behind their module and read as `wifi::Enabled` or
//! `bluetooth::Enabled` at the call site.
//!
//! ```ignore
//! use crownos_config::schema::{appearance, AppearanceKey};
//!
//! let sub = crownos_config::subscribe_key(appearance::DarkMode, |on| set_theme(on));
//! for key in AppearanceKey::ALL {
//!     println!("{key}"); // appearance.dark_mode, appearance.accent, ...
//! }
//! ```

pub mod agents;
pub mod android;
pub mod app_actions;
pub mod appearance;
pub mod bar;
pub mod bluetooth;
pub mod camera;
pub mod clipboard;
pub mod compositor;
pub mod context_access;
pub mod display;
pub mod files;
pub mod glass;
pub mod inference;
pub mod input;
pub mod keybinds;
pub mod lock;
pub mod notification;
pub mod output;
pub mod plugins;
pub mod power;
pub mod recorder;
pub mod screenshot;
pub mod sound;
pub mod theme;
pub mod visual_context;
pub mod voice;
pub mod wifi;

pub use agents::{AccessDecision, Agents, AgentsKey};
pub use android::{Android, AndroidKey};
pub use app_actions::{AppAction, AppActions, AppActionsKey};
pub use appearance::{
    AccentColor, AnimationProfile, Appearance, AppearanceKey, CloseAnimation, MinimizeAnimation,
};
pub use bar::{Bar, BarKey, BarPosition};
pub use bluetooth::{Bluetooth, BluetoothKey};
pub use camera::{BackgroundEffect, Camera, CameraKey, CaptureMode};
pub use clipboard::{Clipboard, ClipboardKey};
pub use compositor::{
    Compositor, CompositorKey, GamingOptions, OutputLayout, OutputSetting, OutputTransform, Vrr,
    WindowRule, WorkspaceMode, WorkspaceScope,
};
pub use context_access::{
    AppKey, AppKeyError, CONTEXT_ENGINE_EXECUTABLE, ContextAccess, ContextAccessKey,
    ContextDecision, Expiry, FLATPAK_ENGINE, FirstUsePolicy, Grant, LAUNCHER_FILE,
    LauncherFileError, LauncherMap, Scope, ScopeSet, USER_FLATPAK_ENGINE, allowed_scopes,
};
pub use display::{Display, DisplayKey};
pub use files::{Files, FilesKey, SortKey, TagColor, ViewMode};
pub use glass::{EdgeGlow, Glass, GlassKey};
pub use inference::{Inference, InferenceKey};
pub use input::{Input, InputKey};
pub use keybinds::{AppKeybind, Binding, Keybinds, KeybindsKey};
pub use lock::{
    Anchor, ClockFont, ClockFrame, ClockLayout, ClockLook, Lock, LockBackground, LockKey,
    LockSlotPosition, Placement, SlotPlacement,
};
pub use notification::{Notifications, NotificationsKey};
pub use output::{ShellRole, output_identity};
pub use plugins::{Decision, Plugins, PluginsKey};
pub use power::{Power, PowerKey};
pub use recorder::{Recorder, RecorderFormat, RecorderKey};
pub use screenshot::{
    ImageFormat, RecordingQuality, Screenshot, ScreenshotKey, VideoCodec, VideoContainer,
};
pub use sound::{Sound, SoundKey};
pub use theme::{AccentGradient, Font, Radii, Theme, ThemeKey};
pub use visual_context::{VisualContext, VisualContextKey};
pub use voice::{Voice, VoiceBackend, VoiceEnhancement, VoiceKey};
pub use wifi::{Wifi, WifiKey};

use crate::patch::{DynSection, PatchError, edit_typed, read_typed};

macro_rules! by_name {
    ($($Section:ty),* $(,)?) => {
        /// Every section name, i.e. every file `crownos-config` owns.
        pub const SECTIONS: &[&str] = &[$(<$Section>::SECTION,)*];

        /// Each key of `section` with the lines of its doc comment; empty for
        /// a section that this crate does not declare.
        pub fn key_docs(section: &str) -> &'static [(&'static str, &'static [&'static str])] {
            $(if section == <$Section>::SECTION {
                return <$Section>::KEY_DOCS;
            })*
            &[]
        }

        /// Writes the user's file of each section with every default commented
        /// out, when the file is missing or its defaults are out of date. The
        /// compositor calls it at the start of each session.
        pub fn write_user_files() {
            $(let _: $Section = crate::load(<$Section>::SECTION);)*
        }

        /// Load the section called `section` and hand it to `read` by name.
        pub fn read_section<R>(
            section: &str,
            read: impl FnOnce(&dyn DynSection) -> Result<R, PatchError>,
        ) -> Result<R, PatchError> {
            $(if section == <$Section>::SECTION {
                return read_typed::<$Section, R>(section, read);
            })*
            Err(PatchError::UnknownSection(section.to_owned()))
        }

        /// Whether `text` is a valid value for `section.key`, without touching disk.
        pub fn check_value(section: &str, key: &str, text: &str) -> Result<(), PatchError> {
            $(if section == <$Section>::SECTION {
                return <$Section>::default().set_ron(key, text);
            })*
            Err(PatchError::UnknownSection(section.to_owned()))
        }

        /// Load, edit by name, and save only if something changed.
        ///
        /// If the section keeps changing during validation, the file stays
        /// unchanged by this call. It returns [`PatchError::Io`] with
        /// [`std::io::ErrorKind::WouldBlock`]. A retry runs `edit` again
        /// with the latest values. Only retry if the callback is safe to repeat.
        pub fn edit_section<R>(
            section: &str,
            edit: impl FnOnce(&mut dyn DynSection) -> Result<R, PatchError>,
        ) -> Result<R, PatchError> {
            $(if section == <$Section>::SECTION {
                return edit_typed::<$Section, R>(section, edit);
            })*
            Err(PatchError::UnknownSection(section.to_owned()))
        }
    };
}

by_name!(
    Agents,
    Android,
    AppActions,
    Appearance,
    Bar,
    Bluetooth,
    Camera,
    Clipboard,
    Compositor,
    ContextAccess,
    Display,
    Files,
    Glass,
    Inference,
    Input,
    Keybinds,
    Lock,
    Notifications,
    Plugins,
    Power,
    Recorder,
    Screenshot,
    Sound,
    Theme,
    VisualContext,
    Voice,
    Wifi,
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_sections_register_their_keys_for_named_edits() {
        for (section, keys) in [
            (AppActions::SECTION, AppActions::KEY_DOCS),
            (Camera::SECTION, Camera::KEY_DOCS),
            (Glass::SECTION, Glass::KEY_DOCS),
        ] {
            assert!(SECTIONS.contains(&section), "{section}");
            assert_eq!(key_docs(section), keys);
        }
    }
}
