//! Fixed-window activity homeostasis and bounded learning-event configuration.

use std::error::Error;
use std::fmt::{Display, Formatter};

/// Number of successful process calls in one homeostasis window.
pub const HOMEOSTASIS_WINDOW_STEPS: u32 = 10;
/// Default target activity in unique spikes per processed step.
pub const DEFAULT_TARGET_RATE_PER_STEP: f64 = 0.2;
/// Default homeostasis gain.
pub const DEFAULT_HOMEOSTASIS_GAIN: f64 = 0.5;
/// Default multiplicative-factor lower bound.
pub const DEFAULT_HOMEOSTASIS_FACTOR_MIN: f64 = 0.5;
/// Default multiplicative-factor upper bound.
pub const DEFAULT_HOMEOSTASIS_FACTOR_MAX: f64 = 1.5;
/// Default synaptic weight maximum in nanoamps.
pub const DEFAULT_HOMEOSTASIS_WEIGHT_MAX_NA: f64 = 2.0;
/// Default retained learning-event count.
pub const DEFAULT_LEARNING_EVENT_LOG_CAPACITY: usize = 4_096;
/// Hard upper bound for retained learning events.
pub const MAX_LEARNING_EVENT_LOG_CAPACITY: usize = 1_000_000;

/// Configuration for ten-call multiplicative activity homeostasis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HomeostasisConfig {
    /// Target unique spikes per processed simulation step; finite and in [0, 1].
    pub target_rate_per_step: f64,
    /// Dimensionless correction gain; finite and in (0, 1].
    pub gain: f64,
    /// Minimum multiplicative factor; finite, positive and no greater than 1.
    pub factor_min: f64,
    /// Maximum multiplicative factor; finite and no less than 1.
    pub factor_max: f64,
    /// Minimum permitted excitatory synaptic weight in nanoamps.
    pub weight_min_na: f64,
    /// Maximum permitted excitatory synaptic weight in nanoamps.
    pub weight_max_na: f64,
}

impl Default for HomeostasisConfig {
    fn default() -> Self {
        Self {
            target_rate_per_step: DEFAULT_TARGET_RATE_PER_STEP,
            gain: DEFAULT_HOMEOSTASIS_GAIN,
            factor_min: DEFAULT_HOMEOSTASIS_FACTOR_MIN,
            factor_max: DEFAULT_HOMEOSTASIS_FACTOR_MAX,
            weight_min_na: 0.0,
            weight_max_na: DEFAULT_HOMEOSTASIS_WEIGHT_MAX_NA,
        }
    }
}

impl HomeostasisConfig {
    /// Validate all finite ranges and the neutral-factor invariant.
    pub fn validate(self) -> Result<(), HomeostasisError> {
        let values = [
            self.target_rate_per_step,
            self.gain,
            self.factor_min,
            self.factor_max,
            self.weight_min_na,
            self.weight_max_na,
        ];
        if values.iter().any(|value| !value.is_finite())
            || !(0.0..=1.0).contains(&self.target_rate_per_step)
            || self.gain <= 0.0
            || self.gain > 1.0
            || self.factor_min <= 0.0
            || self.factor_min > 1.0
            || self.factor_max < 1.0
            || self.factor_min > self.factor_max
            || self.weight_min_na < 0.0
            || self.weight_min_na >= self.weight_max_na
        {
            return Err(HomeostasisError::InvalidConfig);
        }
        Ok(())
    }
}

/// Configuration and validation errors for the M06-003 plasticity primitives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeostasisError {
    InvalidConfig,
    InvalidEventLogCapacity,
}

impl Display for HomeostasisError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfig => write!(formatter, "invalid homeostasis configuration"),
            Self::InvalidEventLogCapacity => write!(formatter, "invalid learning-event log capacity"),
        }
    }
}

impl Error for HomeostasisError {}

/// Capacity policy for the bounded FIFO learning-event log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LearningEventLogConfig {
    pub capacity: usize,
}

impl Default for LearningEventLogConfig {
    fn default() -> Self {
        Self {
            capacity: DEFAULT_LEARNING_EVENT_LOG_CAPACITY,
        }
    }
}

impl LearningEventLogConfig {
    pub fn new(capacity: usize) -> Result<Self, HomeostasisError> {
        let config = Self { capacity };
        config.validate()?;
        Ok(config)
    }

    pub fn validate(self) -> Result<(), HomeostasisError> {
        if !(1..=MAX_LEARNING_EVENT_LOG_CAPACITY).contains(&self.capacity) {
            return Err(HomeostasisError::InvalidEventLogCapacity);
        }
        Ok(())
    }
}
