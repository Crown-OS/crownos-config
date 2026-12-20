//! Local AI models and Suja's base model.
//!
//! Settings > Local AI writes this file. Both crownos-inferenced and sujad
//! watch it for changes.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SujaProvider {
    /// Use the local assistant model when enabled. Otherwise use suja.ron.
    #[default]
    Automatic,
    /// Use the Codex CLI with the user's account.
    Codex,
    /// Use the Claude Code CLI with the user's account.
    ClaudeCode,
}

crate::section! {
    pub struct Inference in "inference", keys InferenceKey {
        /// Runs local models through crownos-inferenced.
        pub enabled as Enabled: bool = false,

        /// The local assistant model ID. If unset, use the first installed model.
        pub base_model as BaseModel: Option<String> = None,

        /// A second model that Suja hands harder questions to. Not set, Suja
        /// has no local expert.
        pub expert_model as ExpertModel: Option<String> = None,

        /// Selects the base model provider for Suja. CLI providers work with local AI off.
        pub suja_provider as Provider: SujaProvider = SujaProvider::Automatic,

        /// Model ID for Codex. If unset, use the CLI default.
        pub codex_model as CodexModel: Option<String> = None,

        /// Model ID or alias for Claude Code. If unset, use the CLI default.
        pub claude_code_model as ClaudeCodeModel: Option<String> = None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_models_are_opt_in() {
        assert!(!Inference::default().enabled);
    }

    #[test]
    fn old_files_keep_the_automatic_provider() -> Result<(), ron::error::SpannedError> {
        let old: Inference = ron::from_str("(enabled: true, base_model: Some(\"gemma\"))")?;
        assert_eq!(old.suja_provider, SujaProvider::Automatic);
        assert_eq!(old.base_model.as_deref(), Some("gemma"));
        Ok(())
    }

    #[test]
    fn round_trips_through_ron() -> Result<(), Box<dyn std::error::Error>> {
        let inference = Inference {
            enabled: true,
            base_model: Some("gemma-4-E2B-it-Q4_0".into()),
            expert_model: Some("Qwen4-35B-A3B-UD-IQ4_XS".into()),
            suja_provider: SujaProvider::ClaudeCode,
            codex_model: Some("test-model".into()),
            claude_code_model: Some("sonnet".into()),
        };
        let text = ron::ser::to_string_pretty(&inference, Default::default())?;
        assert_eq!(ron::from_str::<Inference>(&text)?, inference);
        Ok(())
    }
}
