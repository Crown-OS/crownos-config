# inference

`~/.config/crownos/inference.ron`, the `Inference` section. Generated from `src/schema`; do not edit.

AI models that run on this computer.

The consumers are crownos-inferenced, which serves the models, and sujad,
which talks to them. Both follow this file live. The settings panel's
Local AI page writes it.

## Keys

| Key | Type | Default | What it does |
|---|---|---|---|
| `enabled` | `bool` | `false` | Runs AI models on this computer. Off, crownos-inferenced unloads every model and Suja uses the models in its own configuration. |
| `base_model` | `Option<String>` | `None` | The model Suja talks with, by its id in the models folder. Not set, the first installed model is used. |
| `expert_model` | `Option<String>` | `None` | A second model that Suja hands harder questions to. Not set, Suja has no local expert. |

## Example

The file with every key at its default:

```ron
(
    enabled: false,
    base_model: None,
    expert_model: None,
)
```
