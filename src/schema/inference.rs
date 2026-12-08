//! AI models that run on this computer.
//!
//! The consumers are crownos-inferenced, which serves the models, and sujad,
//! which talks to them. Both follow this file live. The settings panel's
//! Local AI page writes it.

crate::section! {
    pub struct Inference in "inference", keys InferenceKey {
        /// Runs AI models on this computer. Off, crownos-inferenced unloads
        /// every model and Suja uses the models in its own configuration.
        pub enabled as Enabled: bool = false,

        /// The model Suja talks with, by its id in the models folder. Not set,
        /// the first installed model is used.
        pub base_model as BaseModel: Option<String> = None,

        /// A second model that Suja hands harder questions to. Not set, Suja
        /// has no local expert.
        pub expert_model as ExpertModel: Option<String> = None,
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
    fn round_trips_through_ron() {
        let inference = Inference {
            enabled: true,
            base_model: Some("gemma-4-E2B-it-Q4_0".into()),
            expert_model: Some("Qwen4-35B-A3B-UD-IQ4_XS".into()),
        };
        let text = ron::ser::to_string_pretty(&inference, Default::default())
            .expect("serialise inference section");
        assert_eq!(ron::from_str::<Inference>(&text).ok(), Some(inference));
    }
}
