//! Bounded, deterministic, in-memory migration of one module instance's state.
//!
//! This primitive deliberately does not persist state, load migration code,
//! allocate a target runtime generation, or activate a runtime implementation.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};

/// Hard upper bound for a module-state package payload (64 MiB).
pub const HARD_MAX_PAYLOAD_BYTES: usize = 64 * 1024 * 1024;
/// Hard upper bound for a module-state migration path.
pub const HARD_MAX_MIGRATION_STEPS: usize = 8;

type Validator = Arc<dyn Fn(&[u8]) -> Result<(), String> + Send + Sync>;
type Transformer = Arc<dyn Fn(&[u8]) -> Result<Vec<u8>, String> + Send + Sync>;

/// Stable identity and version metadata for one module instance's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleStateDescriptor {
    module_id: String,
    module_instance_id: String,
    implementation_version: String,
    contract_id: String,
    contract_major: u16,
    contract_minor: u16,
    state_schema_id: String,
    state_schema_version: u16,
    state_revision: u64,
    source_runtime_generation: u64,
}

impl ModuleStateDescriptor {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        module_id: impl Into<String>,
        module_instance_id: impl Into<String>,
        implementation_version: impl Into<String>,
        contract_id: impl Into<String>,
        contract_major: u16,
        contract_minor: u16,
        state_schema_id: impl Into<String>,
        state_schema_version: u16,
        state_revision: u64,
        source_runtime_generation: u64,
    ) -> Result<Self, RuntimeStateMigrationError> {
        let value = Self {
            module_id: module_id.into(),
            module_instance_id: module_instance_id.into(),
            implementation_version: implementation_version.into(),
            contract_id: contract_id.into(),
            contract_major,
            contract_minor,
            state_schema_id: state_schema_id.into(),
            state_schema_version,
            state_revision,
            source_runtime_generation,
        };
        value.validate()?;
        Ok(value)
    }

    fn validate(&self) -> Result<(), RuntimeStateMigrationError> {
        validate_identifier(&self.module_id, "module_id")?;
        validate_identifier(&self.module_instance_id, "module_instance_id")?;
        validate_identifier(&self.contract_id, "contract_id")?;
        validate_identifier(&self.state_schema_id, "state_schema_id")?;
        validate_implementation_version(&self.implementation_version)?;
        if self.state_schema_version == 0 {
            return Err(RuntimeStateMigrationError::InvalidDescriptor(
                "state_schema_version must be positive",
            ));
        }
        if self.source_runtime_generation == 0 {
            return Err(RuntimeStateMigrationError::InvalidDescriptor(
                "source_runtime_generation must be positive",
            ));
        }
        Ok(())
    }

    pub fn module_id(&self) -> &str {
        &self.module_id
    }
    pub fn module_instance_id(&self) -> &str {
        &self.module_instance_id
    }
    pub fn implementation_version(&self) -> &str {
        &self.implementation_version
    }
    pub fn contract_id(&self) -> &str {
        &self.contract_id
    }
    pub fn contract_major(&self) -> u16 {
        self.contract_major
    }
    pub fn contract_minor(&self) -> u16 {
        self.contract_minor
    }
    pub fn state_schema_id(&self) -> &str {
        &self.state_schema_id
    }
    pub fn state_schema_version(&self) -> u16 {
        self.state_schema_version
    }
    pub fn state_revision(&self) -> u64 {
        self.state_revision
    }
    pub fn source_runtime_generation(&self) -> u64 {
        self.source_runtime_generation
    }
}

/// Requested target identity. Revision and runtime generation are inherited
/// from the source package and cannot be supplied or rewritten by the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleStateMigrationTarget {
    module_id: String,
    module_instance_id: String,
    implementation_version: String,
    contract_id: String,
    contract_major: u16,
    contract_minor: u16,
    state_schema_id: String,
    state_schema_version: u16,
}

impl ModuleStateMigrationTarget {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        module_id: impl Into<String>,
        module_instance_id: impl Into<String>,
        implementation_version: impl Into<String>,
        contract_id: impl Into<String>,
        contract_major: u16,
        contract_minor: u16,
        state_schema_id: impl Into<String>,
        state_schema_version: u16,
    ) -> Result<Self, RuntimeStateMigrationError> {
        let value = Self {
            module_id: module_id.into(),
            module_instance_id: module_instance_id.into(),
            implementation_version: implementation_version.into(),
            contract_id: contract_id.into(),
            contract_major,
            contract_minor,
            state_schema_id: state_schema_id.into(),
            state_schema_version,
        };
        validate_target(&value)?;
        Ok(value)
    }
}

/// Immutable source package. The declared digest is retained so corrupt or
/// externally supplied packages can be rejected before validation/conversion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleStatePackage {
    descriptor: ModuleStateDescriptor,
    payload: Vec<u8>,
    payload_sha256: [u8; 32],
}

impl ModuleStatePackage {
    pub fn new(
        descriptor: ModuleStateDescriptor,
        payload: Vec<u8>,
    ) -> Result<Self, RuntimeStateMigrationError> {
        descriptor.validate()?;
        let payload_sha256 = sha256(&payload);
        Ok(Self {
            descriptor,
            payload,
            payload_sha256,
        })
    }

    /// Construct a package with a supplied digest. Intended for trusted
    /// deserialization boundaries and checksum-negative tests.
    pub fn from_parts(
        descriptor: ModuleStateDescriptor,
        payload: Vec<u8>,
        payload_sha256: [u8; 32],
    ) -> Result<Self, RuntimeStateMigrationError> {
        descriptor.validate()?;
        Ok(Self {
            descriptor,
            payload,
            payload_sha256,
        })
    }

    pub fn descriptor(&self) -> &ModuleStateDescriptor {
        &self.descriptor
    }
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }
    pub fn payload_sha256(&self) -> &[u8; 32] {
        &self.payload_sha256
    }
}

/// Caller limits. Construction can only lower the frozen hard limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeStateMigrationLimits {
    max_payload_bytes: usize,
    max_steps: usize,
}

impl RuntimeStateMigrationLimits {
    pub fn new(
        max_payload_bytes: usize,
        max_steps: usize,
    ) -> Result<Self, RuntimeStateMigrationError> {
        if max_payload_bytes == 0
            || max_payload_bytes > HARD_MAX_PAYLOAD_BYTES
            || max_steps > HARD_MAX_MIGRATION_STEPS
        {
            return Err(RuntimeStateMigrationError::InvalidLimits);
        }
        Ok(Self {
            max_payload_bytes,
            max_steps,
        })
    }

    pub fn max_payload_bytes(self) -> usize {
        self.max_payload_bytes
    }
    pub fn max_steps(self) -> usize {
        self.max_steps
    }
}

impl Default for RuntimeStateMigrationLimits {
    fn default() -> Self {
        Self {
            max_payload_bytes: HARD_MAX_PAYLOAD_BYTES,
            max_steps: HARD_MAX_MIGRATION_STEPS,
        }
    }
}

/// One static, trusted, one-version-forward migration function.
pub struct RuntimeStateMigrationDefinition {
    id: String,
    module_id: String,
    state_schema_id: String,
    from_version: u16,
    to_version: u16,
    transform: Transformer,
}

impl RuntimeStateMigrationDefinition {
    pub fn new<F>(
        id: impl Into<String>,
        module_id: impl Into<String>,
        state_schema_id: impl Into<String>,
        from_version: u16,
        to_version: u16,
        transform: F,
    ) -> Result<Self, RuntimeStateMigrationError>
    where
        F: Fn(&[u8]) -> Result<Vec<u8>, String> + Send + Sync + 'static,
    {
        let id = id.into();
        let module_id = module_id.into();
        let state_schema_id = state_schema_id.into();
        validate_identifier(&id, "migration_id")?;
        validate_identifier(&module_id, "module_id")?;
        validate_identifier(&state_schema_id, "state_schema_id")?;
        if from_version == 0 || from_version.checked_add(1) != Some(to_version) {
            return Err(RuntimeStateMigrationError::InvalidRegistry(
                "migration edges must advance exactly one positive schema version",
            ));
        }
        Ok(Self {
            id,
            module_id,
            state_schema_id,
            from_version,
            to_version,
            transform: Arc::new(transform),
        })
    }
}

/// A validated, deterministic description of the selected migration path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeStateMigrationPlan {
    source_schema_version: u16,
    target_schema_version: u16,
    migration_ids: Vec<String>,
}

impl RuntimeStateMigrationPlan {
    pub fn source_schema_version(&self) -> u16 {
        self.source_schema_version
    }
    pub fn target_schema_version(&self) -> u16 {
        self.target_schema_version
    }
    pub fn migration_ids(&self) -> &[String] {
        &self.migration_ids
    }
}

/// Payload-free receipt for one successful migration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeStateMigrationReport {
    pub source_schema_version: u16,
    pub target_schema_version: u16,
    pub migration_ids: Vec<String>,
    pub input_bytes: usize,
    pub output_bytes: usize,
    pub source_sha256: [u8; 32],
    pub output_sha256: [u8; 32],
    pub state_revision: u64,
    pub source_runtime_generation: u64,
}

/// Successful result. The payload is separate from its redacted report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigratedModuleState {
    descriptor: ModuleStateDescriptor,
    payload: Vec<u8>,
    report: RuntimeStateMigrationReport,
}

impl MigratedModuleState {
    pub fn descriptor(&self) -> &ModuleStateDescriptor {
        &self.descriptor
    }
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }
    pub fn report(&self) -> &RuntimeStateMigrationReport {
        &self.report
    }
}

/// Fail-closed errors. Error messages intentionally contain metadata only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeStateMigrationError {
    InvalidLimits,
    InvalidDescriptor(&'static str),
    IdentityMismatch(&'static str),
    DowngradeNotAllowed {
        source_version: u16,
        target_version: u16,
    },
    ChecksumMismatch,
    UnknownSchemaVersion(u16),
    MissingMigrationPath {
        source_version: u16,
        target_version: u16,
    },
    InvalidRegistry(&'static str),
    PathTooLong {
        max_steps: usize,
    },
    PayloadTooLarge {
        stage: &'static str,
        max_bytes: usize,
        actual_bytes: usize,
    },
    SourceValidationFailed {
        schema_version: u16,
    },
    MigrationStepFailed {
        migration_id: String,
    },
    TargetValidationFailed {
        schema_version: u16,
    },
}

impl Display for RuntimeStateMigrationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidLimits => write!(
                f,
                "runtime state migration limits must be positive and cannot exceed hard limits"
            ),
            Self::InvalidDescriptor(reason) => {
                write!(f, "invalid runtime state descriptor: {reason}")
            }
            Self::IdentityMismatch(field) => {
                write!(f, "runtime state migration identity mismatch: {field}")
            }
            Self::DowngradeNotAllowed {
                source_version,
                target_version,
            } => write!(
                f,
                "state schema downgrade is not allowed ({source_version} to {target_version})"
            ),
            Self::ChecksumMismatch => write!(f, "runtime state source checksum mismatch"),
            Self::UnknownSchemaVersion(version) => {
                write!(f, "unknown runtime state schema version {version}")
            }
            Self::MissingMigrationPath {
                source_version,
                target_version,
            } => write!(
                f,
                "no runtime state migration path from {source_version} to {target_version}"
            ),
            Self::InvalidRegistry(reason) => {
                write!(f, "runtime state migration registry is invalid: {reason}")
            }
            Self::PathTooLong { max_steps } => {
                write!(f, "runtime state migration path exceeds {max_steps} steps")
            }
            Self::PayloadTooLarge {
                stage,
                max_bytes,
                actual_bytes,
            } => write!(
                f,
                "runtime state payload too large at {stage}: {actual_bytes} bytes (limit {max_bytes})"
            ),
            Self::SourceValidationFailed { schema_version } => {
                write!(f, "source state schema {schema_version} validation failed")
            }
            Self::MigrationStepFailed { migration_id } => {
                write!(f, "migration step {migration_id} failed")
            }
            Self::TargetValidationFailed { schema_version } => {
                write!(f, "target state schema {schema_version} validation failed")
            }
        }
    }
}

impl Error for RuntimeStateMigrationError {}

/// Immutable-after-setup registry of validators and trusted migration steps.
/// Register all entries before calling migrate; every invocation validates
/// the complete registry and fails closed on incomplete/ambiguous definitions.
#[derive(Default)]
pub struct RuntimeStateMigrationRegistry {
    validators: BTreeMap<(String, String, u16), Validator>,
    migrations: BTreeMap<(String, String, u16), RuntimeStateMigrationDefinition>,
    migration_ids: BTreeSet<String>,
    sealed: AtomicBool,
}

impl RuntimeStateMigrationRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_validator<F>(
        &mut self,
        module_id: impl Into<String>,
        state_schema_id: impl Into<String>,
        schema_version: u16,
        validator: F,
    ) -> Result<(), RuntimeStateMigrationError>
    where
        F: Fn(&[u8]) -> Result<(), String> + Send + Sync + 'static,
    {
        if self.sealed.load(Ordering::Acquire) {
            return Err(RuntimeStateMigrationError::InvalidRegistry(
                "registry is frozen",
            ));
        }
        let module_id = module_id.into();
        let state_schema_id = state_schema_id.into();
        validate_identifier(&module_id, "module_id")?;
        validate_identifier(&state_schema_id, "state_schema_id")?;
        if schema_version == 0 {
            return Err(RuntimeStateMigrationError::InvalidRegistry(
                "validator schema version must be positive",
            ));
        }
        let key = (module_id, state_schema_id, schema_version);
        if self.validators.contains_key(&key) {
            return Err(RuntimeStateMigrationError::InvalidRegistry(
                "duplicate schema validator",
            ));
        }
        self.validators.insert(key, Arc::new(validator));
        Ok(())
    }

    pub fn register_migration(
        &mut self,
        definition: RuntimeStateMigrationDefinition,
    ) -> Result<(), RuntimeStateMigrationError> {
        if self.sealed.load(Ordering::Acquire) {
            return Err(RuntimeStateMigrationError::InvalidRegistry(
                "registry is frozen",
            ));
        }
        let key = (
            definition.module_id.clone(),
            definition.state_schema_id.clone(),
            definition.from_version,
        );
        if self.migration_ids.contains(&definition.id) {
            return Err(RuntimeStateMigrationError::InvalidRegistry(
                "duplicate migration ID",
            ));
        }
        if self.migrations.contains_key(&key) {
            return Err(RuntimeStateMigrationError::InvalidRegistry(
                "duplicate or ambiguous outgoing migration edge",
            ));
        }
        self.migration_ids.insert(definition.id.clone());
        self.migrations.insert(key, definition);
        Ok(())
    }

    pub fn validate(&self) -> Result<(), RuntimeStateMigrationError> {
        for ((module_id, schema_id, from), edge) in &self.migrations {
            if !self
                .validators
                .contains_key(&(module_id.clone(), schema_id.clone(), *from))
            {
                return Err(RuntimeStateMigrationError::InvalidRegistry(
                    "migration source validator is missing",
                ));
            }
            if !self.validators.contains_key(&(
                module_id.clone(),
                schema_id.clone(),
                edge.to_version,
            )) {
                return Err(RuntimeStateMigrationError::InvalidRegistry(
                    "migration target validator is missing",
                ));
            }
        }
        self.sealed.store(true, Ordering::Release);
        Ok(())
    }

    pub fn plan(
        &self,
        module_id: &str,
        state_schema_id: &str,
        source_version: u16,
        target_version: u16,
        max_steps: usize,
    ) -> Result<RuntimeStateMigrationPlan, RuntimeStateMigrationError> {
        self.validate()?;
        if max_steps > HARD_MAX_MIGRATION_STEPS {
            return Err(RuntimeStateMigrationError::InvalidLimits);
        }
        if source_version == 0 || target_version == 0 {
            return Err(RuntimeStateMigrationError::InvalidRegistry(
                "schema versions must be positive",
            ));
        }
        if target_version < source_version {
            return Err(RuntimeStateMigrationError::DowngradeNotAllowed {
                source_version,
                target_version,
            });
        }
        let mut ids = Vec::new();
        let mut version = source_version;
        while version < target_version {
            if ids.len() >= max_steps {
                return Err(RuntimeStateMigrationError::PathTooLong { max_steps });
            }
            let edge = self
                .migrations
                .get(&(module_id.to_owned(), state_schema_id.to_owned(), version))
                .ok_or(RuntimeStateMigrationError::MissingMigrationPath {
                    source_version,
                    target_version,
                })?;
            ids.push(edge.id.clone());
            version = edge.to_version;
        }
        Ok(RuntimeStateMigrationPlan {
            source_schema_version: source_version,
            target_schema_version: target_version,
            migration_ids: ids,
        })
    }

    pub fn migrate(
        &self,
        source: &ModuleStatePackage,
        target: &ModuleStateMigrationTarget,
        limits: RuntimeStateMigrationLimits,
    ) -> Result<MigratedModuleState, RuntimeStateMigrationError> {
        source.descriptor.validate()?;
        validate_target(target)?;
        self.validate()?;
        validate_identity(&source.descriptor, target)?;
        if target.state_schema_version < source.descriptor.state_schema_version {
            return Err(RuntimeStateMigrationError::DowngradeNotAllowed {
                source_version: source.descriptor.state_schema_version,
                target_version: target.state_schema_version,
            });
        }
        check_payload_size("source", source.payload.len(), limits.max_payload_bytes)?;
        if sha256(&source.payload) != source.payload_sha256 {
            return Err(RuntimeStateMigrationError::ChecksumMismatch);
        }

        let plan = self.plan(
            &source.descriptor.module_id,
            &source.descriptor.state_schema_id,
            source.descriptor.state_schema_version,
            target.state_schema_version,
            limits.max_steps,
        )?;
        let source_validator = self
            .validators
            .get(&(
                source.descriptor.module_id.clone(),
                source.descriptor.state_schema_id.clone(),
                source.descriptor.state_schema_version,
            ))
            .ok_or(RuntimeStateMigrationError::UnknownSchemaVersion(
                source.descriptor.state_schema_version,
            ))?;
        source_validator(&source.payload).map_err(|_| {
            RuntimeStateMigrationError::SourceValidationFailed {
                schema_version: source.descriptor.state_schema_version,
            }
        })?;

        let mut current = source.payload.clone();
        let mut current_version = source.descriptor.state_schema_version;
        for migration_id in &plan.migration_ids {
            let edge = self
                .migrations
                .get(&(
                    source.descriptor.module_id.clone(),
                    source.descriptor.state_schema_id.clone(),
                    current_version,
                ))
                .ok_or(RuntimeStateMigrationError::MissingMigrationPath {
                    source_version: source.descriptor.state_schema_version,
                    target_version: target.state_schema_version,
                })?;
            let output = (edge.transform)(&current).map_err(|_| {
                RuntimeStateMigrationError::MigrationStepFailed {
                    migration_id: migration_id.clone(),
                }
            })?;
            check_payload_size(
                "intermediate output",
                output.len(),
                limits.max_payload_bytes,
            )?;
            let validator = self
                .validators
                .get(&(
                    source.descriptor.module_id.clone(),
                    source.descriptor.state_schema_id.clone(),
                    edge.to_version,
                ))
                .ok_or(RuntimeStateMigrationError::InvalidRegistry(
                    "intermediate validator is missing",
                ))?;
            validator(&output).map_err(|_| RuntimeStateMigrationError::TargetValidationFailed {
                schema_version: edge.to_version,
            })?;
            current = output;
            current_version = edge.to_version;
        }

        let mut descriptor = source.descriptor.clone();
        descriptor.implementation_version = target.implementation_version.clone();
        descriptor.state_schema_version = target.state_schema_version;
        let output_sha256 = sha256(&current);
        let report = RuntimeStateMigrationReport {
            source_schema_version: source.descriptor.state_schema_version,
            target_schema_version: target.state_schema_version,
            migration_ids: plan.migration_ids,
            input_bytes: source.payload.len(),
            output_bytes: current.len(),
            source_sha256: source.payload_sha256,
            output_sha256,
            state_revision: source.descriptor.state_revision,
            source_runtime_generation: source.descriptor.source_runtime_generation,
        };
        Ok(MigratedModuleState {
            descriptor,
            payload: current,
            report,
        })
    }
}

fn validate_identity(
    source: &ModuleStateDescriptor,
    target: &ModuleStateMigrationTarget,
) -> Result<(), RuntimeStateMigrationError> {
    if source.module_id != target.module_id {
        return Err(RuntimeStateMigrationError::IdentityMismatch("module_id"));
    }
    if source.module_instance_id != target.module_instance_id {
        return Err(RuntimeStateMigrationError::IdentityMismatch(
            "module_instance_id",
        ));
    }
    if source.contract_id != target.contract_id {
        return Err(RuntimeStateMigrationError::IdentityMismatch("contract_id"));
    }
    if source.contract_major != target.contract_major {
        return Err(RuntimeStateMigrationError::IdentityMismatch(
            "contract_major",
        ));
    }
    if source.contract_minor != target.contract_minor {
        return Err(RuntimeStateMigrationError::IdentityMismatch(
            "contract_minor",
        ));
    }
    if source.state_schema_id != target.state_schema_id {
        return Err(RuntimeStateMigrationError::IdentityMismatch(
            "state_schema_id",
        ));
    }
    Ok(())
}

fn validate_target(target: &ModuleStateMigrationTarget) -> Result<(), RuntimeStateMigrationError> {
    validate_identifier(&target.module_id, "module_id")?;
    validate_identifier(&target.module_instance_id, "module_instance_id")?;
    validate_identifier(&target.contract_id, "contract_id")?;
    validate_identifier(&target.state_schema_id, "state_schema_id")?;
    validate_implementation_version(&target.implementation_version)?;
    if target.state_schema_version == 0 {
        return Err(RuntimeStateMigrationError::InvalidDescriptor(
            "state_schema_version must be positive",
        ));
    }
    Ok(())
}

fn validate_identifier(value: &str, field: &'static str) -> Result<(), RuntimeStateMigrationError> {
    let bytes = value.as_bytes();
    let valid_first = bytes.first().is_some_and(u8::is_ascii_alphanumeric);
    let valid_rest = bytes.iter().all(|byte| {
        byte.is_ascii_alphanumeric() || matches!(*byte, b'.' | b'_' | b':' | b'/' | b'-')
    });
    if bytes.is_empty() || bytes.len() > 128 || !valid_first || !valid_rest {
        return Err(RuntimeStateMigrationError::InvalidDescriptor(field));
    }
    Ok(())
}

fn validate_implementation_version(value: &str) -> Result<(), RuntimeStateMigrationError> {
    if value.is_empty()
        || value.len() > 64
        || !value.is_ascii()
        || !value.bytes().all(|byte| (0x20..=0x7e).contains(&byte))
    {
        return Err(RuntimeStateMigrationError::InvalidDescriptor(
            "implementation_version",
        ));
    }
    Ok(())
}

fn check_payload_size(
    stage: &'static str,
    actual_bytes: usize,
    max_bytes: usize,
) -> Result<(), RuntimeStateMigrationError> {
    if actual_bytes > max_bytes {
        return Err(RuntimeStateMigrationError::PayloadTooLarge {
            stage,
            max_bytes,
            actual_bytes,
        });
    }
    Ok(())
}

fn sha256(payload: &[u8]) -> [u8; 32] {
    Sha256::digest(payload).into()
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn identifier_validation_uses_ascii_grammar() {
        assert!(validate_identifier("org.neuralcore:test/module-1", "id").is_ok());
        assert!(validate_identifier("", "id").is_err());
        assert!(validate_identifier("_starts-wrong", "id").is_err());
        assert!(validate_identifier("has space", "id").is_err());
        assert!(validate_identifier("非ascii", "id").is_err());
    }

    #[test]
    fn caller_limits_cannot_raise_hard_caps() {
        assert!(RuntimeStateMigrationLimits::new(1, 0).is_ok());
        assert!(RuntimeStateMigrationLimits::new(HARD_MAX_PAYLOAD_BYTES + 1, 1).is_err());
        assert!(RuntimeStateMigrationLimits::new(1, HARD_MAX_MIGRATION_STEPS + 1).is_err());
    }
}
