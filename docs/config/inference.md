# inference

`~/.config/crownos/inference.ron`, the `Inference` section. Generated from `src/schema`; do not edit.

Local AI models and Suja's base model.

Settings > Local AI writes this file. Both crownos-inferenced and sujad
watch it for changes.

## Keys

| Key | Type | Default | What it does |
|---|---|---|---|
| `enabled` | `bool` | `false` | Runs local models through crownos-inferenced. |
| `base_model` | `Option<String>` | `None` | The local assistant model ID. If unset, use the first installed model. |
| `expert_model` | `Option<String>` | `None` | A second model that Suja hands harder questions to. Not set, Suja has no local expert. |
| `suja_provider` | `SujaProvider` | `Automatic` | Selects the base model provider for Suja. CLI providers work with local AI off. |
| `codex_model` | `Option<String>` | `None` | Model ID for Codex. If unset, use the CLI default. |
| `claude_code_model` | `Option<String>` | `None` | Model ID or alias for Claude Code. If unset, use the CLI default. |

## Types

### `SujaProvider`

| Variant | What it means |
|---|---|
| `Automatic` (default) | Use the local assistant model when enabled. Otherwise use suja.ron. |
| `Codex` | Use the Codex CLI with the user's account. |
| `ClaudeCode` | Use the Claude Code CLI with the user's account. |

## Example

The file with every key at its default:

```ron
(
    enabled: false,
    base_model: None,
    expert_model: None,
    suja_provider: Automatic,
    codex_model: None,
    claude_code_model: None,
)
```
