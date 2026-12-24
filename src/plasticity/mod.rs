//! Fixed-topology synaptic plasticity primitives.

mod coordinator;
mod event_log;
mod hebbian;
mod homeostasis;
mod stdp;

pub use coordinator::{
    PLASTICITY_COORDINATOR_SNAPSHOT_SCHEMA_VERSION, PlasticityCoordinator,
    PlasticityCoordinatorError, PlasticityCoordinatorSnapshot, PlasticityMode,
    PlasticityStepReport,
};

pub use event_log::{
    LearningEvent, LearningEventDraft, LearningEventLog, LearningEventLogError,
    LearningEventLogSnapshot, LearningEventReason, LearningRule,
};

pub use homeostasis::{
    DEFAULT_HOMEOSTASIS_FACTOR_MAX, DEFAULT_HOMEOSTASIS_FACTOR_MIN, DEFAULT_HOMEOSTASIS_GAIN,
    DEFAULT_HOMEOSTASIS_WEIGHT_MAX_NA, DEFAULT_LEARNING_EVENT_LOG_CAPACITY,
    DEFAULT_TARGET_RATE_PER_STEP, HOMEOSTASIS_WINDOW_STEPS, HomeostasisConfig, HomeostasisEngine,
    HomeostasisEngineSnapshot, HomeostasisError, HomeostasisSpikeCountSnapshot,
    HomeostasisStepReport, HomeostasisUpdateReason, HomeostasisWeightUpdate,
    LearningEventLogConfig, MAX_LEARNING_EVENT_LOG_CAPACITY,
};

pub use hebbian::{
    HebbianConfig, HebbianEngine, HebbianEngineSnapshot, HebbianError, HebbianStepReport,
    HebbianUpdateReason, HebbianWeightUpdate,
};

pub use stdp::{
    STDP_SNAPSHOT_SCHEMA_VERSION, StdpConfig, StdpEngine, StdpEngineSnapshot, StdpError,
    StdpStepReport, StdpTraceSnapshot, StdpWeightUpdate,
};
