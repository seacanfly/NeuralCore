//! Fixed-topology synaptic plasticity primitives.

mod hebbian;
mod stdp;

pub use hebbian::{
    HebbianConfig, HebbianEngine, HebbianError, HebbianStepReport, HebbianUpdateReason,
    HebbianWeightUpdate,
};

pub use stdp::{
    STDP_SNAPSHOT_SCHEMA_VERSION, StdpConfig, StdpEngine, StdpEngineSnapshot, StdpError,
    StdpStepReport, StdpTraceSnapshot, StdpWeightUpdate,
};
