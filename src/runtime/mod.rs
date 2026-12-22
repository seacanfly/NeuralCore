//! Runtime context creation and orchestration.

mod core;
pub mod migration;

pub use core::NeuralCore;

pub use migration::{
    HARD_MAX_MIGRATION_STEPS, HARD_MAX_PAYLOAD_BYTES, MigratedModuleState, ModuleStateDescriptor,
    RuntimeStateMigrationError, RuntimeStateMigrationReport, ModuleStateMigrationTarget,
    ModuleStatePackage, RuntimeStateMigrationDefinition, RuntimeStateMigrationLimits,
    RuntimeStateMigrationPlan, RuntimeStateMigrationRegistry,
};
