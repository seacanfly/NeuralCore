//! Fixed-topology synaptic plasticity primitives.

mod stdp;

pub use stdp::{
    STDP_SNAPSHOT_SCHEMA_VERSION, StdpConfig, StdpEngine, StdpEngineSnapshot, StdpError,
    StdpStepReport, StdpTraceSnapshot, StdpWeightUpdate,
};
