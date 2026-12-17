# clipboard

`~/.config/crownos/clipboard.ron`, the `Clipboard` section. Generated from `src/schema`; do not edit.

The clipboard manager: how much of what was copied outlives the app that
copied it.

The consumer is [crownos-clipboard], which reads this file at startup.

[crownos-clipboard]: https://github.com/crown-os/crownos-clipboard

## Keys

| Key | Type | Default | What it does |
|---|---|---|---|
| `history_size` | `u32` | `50` | How many past copies to remember. Zero keeps only the current one. |
| `max_entry_mib` | `u32` | `16` | The largest copy kept, in MiB, counting every format it was offered in. Anything bigger still pastes while its app is running but is neither remembered nor kept alive after it exits. |
| `max_history_mib` | `u32` | `64` | Memory budget for retained clipboard payloads across history, in MiB, counting each unique payload once across formats and entries. This caps retained payload bytes rather than total process RSS (which also includes MIME metadata, container overhead, and allocator caching). Older copies are dropped first to stay within this limit; a single copy larger than this budget is not kept in history, though it still stays alive as the current clipboard while within `max_entry_mib`. Zero keeps only the current copy. |
| `persist_primary` | `bool` | `false` | Also keep the primary selection (middle-click paste) alive after its app exits. Off by default: it changes on every text highlight. |

## Example

The file with every key at its default:

```ron
(
    history_size: 50,
    max_entry_mib: 16,
    max_history_mib: 64,
    persist_primary: false,
)
```
