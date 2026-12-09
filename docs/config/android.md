# android

`~/.config/crownos/android.ron`, the `Android` section. Generated from `src/schema`; do not edit.

Android apps, run by `crown-androidd`.

The consumers are `crown-androidd`, which follows this file live, and the
settings panel's Android apps page, which writes it.

## Keys

| Key | Type | Default | What it does |
|---|---|---|---|
| `idle_minutes` | `u32` | `5` | Stop Android this many minutes after its last window closes, to give the memory back. Zero keeps it running until the session ends. |
| `share_downloads` | `bool` | `true` | Show the Downloads folder to Android apps. |
| `share_pictures` | `bool` | `false` | Show the Pictures folder to Android apps. |

## Example

The file with every key at its default:

```ron
(
    idle_minutes: 5,
    share_downloads: true,
    share_pictures: false,
)
```
