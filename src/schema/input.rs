//! Text and pointer input: dictation, the keyboard, the mouse and the
//! trackpad.
//!
//! The section is the file behind the settings panel's *Input* page. Each
//! field has the prefix of its device, so a new setting does not have to
//! rename one that is already there.
//!
//! [crowndictator] reads the dictation keys at startup and follows them
//! live: turning the feature off releases its keyboard grab, and changing the
//! shortcut re-arms it without a restart. The compositor follows the keyboard,
//! mouse and trackpad keys live, and applies them to each device again when it
//! is plugged in.
//!
//! [crowndictator]: https://github.com/crown-os/crowndictator

use crate::keybind::Keybind;

crate::section! {
    pub struct Input in "input", keys InputKey {
        /// Whether push-to-talk dictation runs at all.
        ///
        /// Off means the daemon stays resident but the shortcut does nothing
        /// and no microphone is ever opened. The shortcut and the device below
        /// are remembered rather than forgotten, so turning it back on restores
        /// the setup that was already there.
        pub dictation_enabled as DictationEnabled: bool = true,

        /// Which microphone to record from, by its PipeWire node name (such as
        /// `alsa_input.pci-0000_00_1f.3.analog-stereo`, as `audio::sources()` lists
        /// it), or `None` for whatever the system's default input is.
        ///
        /// `None` is the honest default: the system default follows the user's
        /// headset in and out, and pinning a name is the exception rather than
        /// the rule. A name that no longer matches any device falls back to the
        /// default rather than failing to record.
        pub dictation_microphone as DictationMicrophone: Option<String> = None,

        /// The push-to-talk shortcut: held to record, released to transcribe.
        ///
        /// Held rather than struck, which is why a modifier-only chord is a
        /// reasonable thing to put here — see [`Keybind`].
        pub dictation_hotkey as DictationHotkey: Keybind = Keybind::SUPER_SPACE,

        /// Whether to run speech recognition on the GPU when one is available.
        ///
        /// The same switch as crowndictator's `--cpu` flag, from the other
        /// direction. Falling back to the CPU is automatic when there is no
        /// usable GPU, so this only matters on a machine that has one and wants
        /// it left alone.
        pub dictation_gpu as DictationGpu: bool = true,

        /// How long a held key waits before it starts repeating, in
        /// milliseconds.
        ///
        /// The compositor has always used 200 ms, so that stays the default.
        pub keyboard_repeat_delay as KeyboardRepeatDelay: u16 = 200,

        /// How many times a second a held key repeats once it has started.
        ///
        /// The compositor has always used 65 per second. (This key briefly
        /// defaulted to 200, which is the delay's value; nothing read it.)
        pub keyboard_repeat_rate as KeyboardRepeatRate: u16 = 65,

        /// Swap the Caps Lock and Escape keys.
        pub swap_caps_and_esc as SwapCapsAndEsc: bool = true,

        /// Whether the mouse pointer moves farther when the mouse moves
        /// faster. Off moves the pointer the same distance at each speed,
        /// which some games and drawing apps need.
        pub mouse_acceleration as MouseAcceleration: bool = true,

        /// Whether the mouse wheel scrolls the content in the direction that
        /// the wheel turns, as on a touch screen. Off scrolls the view.
        pub mouse_natural_scroll as MouseNaturalScroll: bool = false,

        /// The mouse pointer speed, from 0 (slowest) to 100 (fastest). 50 is
        /// the libinput default.
        pub mouse_sensitivity as MouseSensitivity: f64 = 50.0,

        /// Whether two fingers on the trackpad move the content in the
        /// direction that the fingers move, as on a touch screen.
        pub trackpad_natural_scroll as TrackpadNaturalScroll: bool = false,

        /// The trackpad pointer speed, from 0 (slowest) to 100 (fastest). 50
        /// is the libinput default.
        pub trackpad_sensitivity as TrackpadSensitivity: f64 = 50.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keybind::KeyCode;

    /// The default this section ships is the shortcut crowndictator has always
    /// used, so an install that has never opened the settings panel behaves
    /// exactly as it did before the file existed.
    #[test]
    fn the_default_is_push_to_talk_on_super_space() {
        let input = Input::default();

        assert!(input.dictation_enabled);
        assert_eq!(input.dictation_microphone, None);
        assert_eq!(input.dictation_hotkey.key, Some(KeyCode::Space));
        assert!(input.dictation_hotkey.mods.meta);
        assert_eq!(input.dictation_hotkey.to_string(), "Super+Space");
    }

    /// The shortcut is the one field in the schema that is not a primitive, so
    /// it is the one worth proving survives the file.
    #[test]
    fn the_shortcut_is_written_as_a_string() {
        let text = ron::ser::to_string_pretty(&Input::default(), Default::default())
            .expect("serialise input section");

        assert!(
            text.contains("dictation_hotkey: \"Super+Space\""),
            "the shortcut should be hand-editable, got:\n{text}"
        );
        assert_eq!(
            ron::from_str::<Input>(&text).expect("parse back"),
            Input::default()
        );
    }

    #[test]
    fn a_file_without_the_swap_key_swaps_caps_and_escape() {
        let input: Input = crate::parser::options()
            .from_str("(dictation_enabled: false)")
            .expect("parse partial input section");

        assert!(input.swap_caps_and_esc);
    }

    #[test]
    fn key_repeat_defaults_to_the_compositor_values() {
        let input = Input::default();

        assert_eq!(input.keyboard_repeat_delay, 200);
        assert_eq!(input.keyboard_repeat_rate, 65);
    }

    #[test]
    fn a_file_can_set_either_repeat_key_alone() {
        let input: Input = crate::parser::options()
            .from_str("(keyboard_repeat_delay: 350)")
            .expect("parse partial input section");

        assert_eq!(input.keyboard_repeat_delay, 350);
        assert_eq!(input.keyboard_repeat_rate, 65);
    }

    #[test]
    fn a_file_without_the_pointer_keys_keeps_the_libinput_behaviour() {
        let input: Input = crate::parser::options()
            .from_str("(dictation_enabled: false)")
            .expect("parse partial input section");

        assert!(input.mouse_acceleration);
        assert!(!input.mouse_natural_scroll);
        assert!(!input.trackpad_natural_scroll);
        assert_eq!(input.mouse_sensitivity, 50.0);
        assert_eq!(input.trackpad_sensitivity, 50.0);
    }
}
