# input

`~/.config/crownos/input.ron`, the `Input` section. Generated from `src/schema`; do not edit.

Text and pointer input: dictation, the keyboard, the mouse and the
trackpad.

The section is the file behind the settings panel's *Input* page. Each
field has the prefix of its device, so a new setting does not have to
rename one that is already there.

[crowndictator] reads the dictation keys at startup and follows them
live: turning the feature off releases its keyboard grab, and changing the
shortcut re-arms it without a restart. The compositor follows the keyboard,
mouse and trackpad keys live, and applies them to each device again when it
is plugged in.

[crowndictator]: https://github.com/crown-os/crowndictator

## Keys

| Key | Type | Default | What it does |
|---|---|---|---|
| `dictation_enabled` | `bool` | `true` | Whether push-to-talk dictation runs at all. Off means the daemon stays resident but the shortcut does nothing and no microphone is ever opened. The shortcut and the device below are remembered rather than forgotten, so turning it back on restores the setup that was already there. |
| `dictation_microphone` | `Option<String>` | `None` | Which microphone to record from, by its PipeWire node name (such as `alsa_input.pci-0000_00_1f.3.analog-stereo`, as `audio::sources()` lists it), or `None` for whatever the system's default input is. `None` is the honest default: the system default follows the user's headset in and out, and pinning a name is the exception rather than the rule. A name that no longer matches any device falls back to the default rather than failing to record. |
| `dictation_hotkey` | `Keybind` | `"Super+Space"` | The push-to-talk shortcut: held to record, released to transcribe. Held rather than struck, which is why a modifier-only chord is a reasonable thing to put here — see `Keybind`. |
| `dictation_gpu` | `bool` | `true` | Whether to run speech recognition on the GPU when one is available. The same switch as crowndictator's `--cpu` flag, from the other direction. Falling back to the CPU is automatic when there is no usable GPU, so this only matters on a machine that has one and wants it left alone. |
| `dictation_model` | `DictationModel` | `NemotronSpeech06B` | Which speech recognition model crowndictator loads. Defaults to `DictationModel::NemotronSpeech06B` (English with punctuation and capitalization). `DictationModel::ParakeetRealtime120M` is a lighter alternative that runs faster on CPU and outputs lowercase, unpunctuated English. Changing this setting applies between utterances without interrupting an active recording. |
| `keyboard_repeat_delay` | `u16` | `200` | How long a held key waits before it starts repeating, in milliseconds. The compositor has always used 200 ms, so that stays the default. |
| `keyboard_repeat_rate` | `u16` | `65` | How many times a second a held key repeats once it has started. The compositor has always used 65 per second. (This key briefly defaulted to 200, which is the delay's value; nothing read it.) |
| `swap_caps_and_esc` | `bool` | `true` | Swap the Caps Lock and Escape keys. |
| `mouse_acceleration` | `bool` | `true` | Whether the mouse pointer moves farther when the mouse moves faster. Off moves the pointer the same distance at each speed, which some games and drawing apps need. |
| `mouse_natural_scroll` | `bool` | `false` | Whether the mouse wheel scrolls the content in the direction that the wheel turns, as on a touch screen. Off scrolls the view. |
| `mouse_sensitivity` | `f64` | `50.0` | The mouse pointer speed, from 0 (slowest) to 100 (fastest). 50 is the libinput default. |
| `trackpad_natural_scroll` | `bool` | `false` | Whether two fingers on the trackpad move the content in the direction that the fingers move, as on a touch screen. |
| `trackpad_sensitivity` | `f64` | `50.0` | The trackpad pointer speed, from 0 (slowest) to 100 (fastest). 50 is the libinput default. |

## Types

### `DictationModel`

Which local speech-to-text model [crowndictator] runs for dictation.

[crowndictator]: https://github.com/crown-os/crowndictator

| Variant | What it means |
|---|---|
| `NemotronSpeech06B` (default) | NVIDIA Nemotron Speech Streaming 0.6B: highest accuracy with English punctuation and capitalization. |
| `ParakeetRealtime120M` | NVIDIA Parakeet Realtime EOU 120M: lighter, faster on CPU, outputs lowercase unpunctuated English. |

## Example

The file with every key at its default:

```ron
(
    dictation_enabled: true,
    dictation_microphone: None,
    dictation_hotkey: "Super+Space",
    dictation_gpu: true,
    dictation_model: NemotronSpeech06B,
    keyboard_repeat_delay: 200,
    keyboard_repeat_rate: 65,
    swap_caps_and_esc: true,
    mouse_acceleration: true,
    mouse_natural_scroll: false,
    mouse_sensitivity: 50.0,
    trackpad_natural_scroll: false,
    trackpad_sensitivity: 50.0,
)
```
