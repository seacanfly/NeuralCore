//! Validated core configuration.

use super::CoreError;

/// Immutable configuration for one NeuralCore library context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreConfig {
    instance_name: String,
}

impl CoreConfig {
    /// Create a configuration using a human-readable instance name.
    ///
    /// Names must contain 1 to 64 UTF-8 bytes, must not be whitespace-only,
    /// and must not contain control characters.
    pub fn new(instance_name: impl Into<String>) -> Result<Self, CoreError> {
        let instance_name = instance_name.into();
        if instance_name.trim().is_empty()
            || instance_name.len() > 64
            || instance_name.chars().any(char::is_control)
        {
            return Err(CoreError::InvalidInstanceName);
        }

        Ok(Self { instance_name })
    }

    /// Return the validated instance name.
    pub fn instance_name(&self) -> &str {
        &self.instance_name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_valid_instance_name() {
        let config = CoreConfig::new("test-core").expect("valid name");
        assert_eq!(config.instance_name(), "test-core");
    }

    #[test]
    fn rejects_empty_and_whitespace_names() {
        assert_eq!(CoreConfig::new(""), Err(CoreError::InvalidInstanceName));
        assert_eq!(CoreConfig::new("   "), Err(CoreError::InvalidInstanceName));
    }

    #[test]
    fn rejects_names_over_sixty_four_bytes() {
        let name = "a".repeat(65);
        assert_eq!(CoreConfig::new(name), Err(CoreError::InvalidInstanceName));
    }

    #[test]
    fn rejects_control_characters() {
        assert_eq!(
            CoreConfig::new("bad\nname"),
            Err(CoreError::InvalidInstanceName)
        );
    }
}
