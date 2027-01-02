use std::collections::{HashMap, HashSet};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::time::{Duration, Instant};

const MAX_ITERATIONS: usize = 64;
const MAX_ACTIONS: usize = 500;
const MAX_REPEATED_STATES: usize = 5;
const MAX_PLAN_RETRIES: usize = 3;
const DEFAULT_MAX_PROVIDER_CALLS: usize = 64;
const MAX_PROVIDER_CALLS: usize = 640;
const MAX_DELEGATIONS: usize = 64;
const DEFAULT_PROVIDER_CALL_TIMEOUT: Duration = Duration::from_secs(120);
const MAX_PROVIDER_CALL_TIMEOUT: Duration = Duration::from_secs(900);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TargetScope {
    Auto,
    Project,
    Pc,
}

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub enum RiskTier {
    Tiny,
    #[default]
    Normal,
    High,
    Production,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RiskAssessment {
    pub tier: RiskTier,
    pub evidence_ref: String,
    pub uncertain: bool,
}

impl RiskTier {
    fn initial_plan_mode(self) -> PlanMode {
        match self {
            Self::Tiny => PlanMode::Fast,
            Self::Normal => PlanMode::Iterative,
            Self::High | Self::Production => PlanMode::Thorough,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlanMode {
    Fast,
    Iterative,
    Thorough,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ExecutionMode {
    ReadOnly,
    LocalReversible,
    SharedState,
    Production,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Action {
    pub id: String,
    pub description: String,
    pub required_mode: ExecutionMode,
    pub idempotency_key: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutionAuthority {
    pub ceiling: ExecutionMode,
    pub authorization_ref: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ActionResult {
    Progress {
        state_fingerprint: String,
        evidence_ref: String,
    },
    NoProgress {
        state_fingerprint: String,
        reason: String,
    },
    RequestReplan {
        reason: String,
    },
    NeedsApproval {
        reason: String,
    },
    Complete {
        state_fingerprint: String,
        evidence_ref: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Verification {
    Satisfied,
    Incomplete {
        state_fingerprint: String,
        reason: String,
    },
    Blocked {
        reason: String,
    },
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ProviderErrorPolicy {
    #[default]
    Redact,
    Preserve,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PlanningRetryDisposition {
    #[default]
    DoNotRetry,
    SafeToRetry,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlanningError {
    message: String,
    retry_disposition: PlanningRetryDisposition,
}

impl PlanningError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            retry_disposition: PlanningRetryDisposition::DoNotRetry,
        }
    }

    pub fn safe_to_retry(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            retry_disposition: PlanningRetryDisposition::SafeToRetry,
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn retry_disposition(&self) -> PlanningRetryDisposition {
        self.retry_disposition
    }
}

impl From<String> for PlanningError {
    fn from(message: String) -> Self {
        Self::new(message)
    }
}

impl From<&str> for PlanningError {
    fn from(message: &str) -> Self {
        Self::new(message)
    }
}

#[derive(Clone, Debug, Default)]
pub struct CancellationToken {
    cancelled: Arc<AtomicBool>,
}

impl CancellationToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
}

#[derive(Clone, Debug)]
pub struct ProviderCallContext {
    deadline: Instant,
    cancellation: CancellationToken,
    delegation_budget: DelegationBudget,
}

impl ProviderCallContext {
    pub fn deadline(&self) -> Instant {
        self.deadline
    }

    pub fn cancellation_token(&self) -> &CancellationToken {
        &self.cancellation
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancellation.is_cancelled()
    }

    pub fn is_expired(&self) -> bool {
        Instant::now() >= self.deadline
    }

    pub fn should_stop(&self) -> bool {
        self.is_cancelled() || self.is_expired()
    }

    pub fn remaining_time(&self) -> Duration {
        self.deadline.saturating_duration_since(Instant::now())
    }

    pub fn try_start_delegation(&self) -> bool {
        self.delegation_budget.try_start()
    }

    pub fn delegations_started(&self) -> usize {
        self.delegation_budget.started()
    }
}

#[derive(Clone, Debug)]
struct DelegationBudget {
    maximum: usize,
    started: Arc<AtomicUsize>,
}

impl DelegationBudget {
    fn new(maximum: usize) -> Self {
        Self {
            maximum,
            started: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn try_start(&self) -> bool {
        self.started
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |started| {
                (started < self.maximum).then_some(started + 1)
            })
            .is_ok()
    }

    fn started(&self) -> usize {
        self.started.load(Ordering::Acquire)
    }
}

pub trait RuntimeProvider {
    fn resolve_scope(
        &mut self,
        requested: TargetScope,
        _context: &ProviderCallContext,
    ) -> Result<TargetScope, String> {
        match requested {
            TargetScope::Auto => Err("Automatic scope requires a runtime resolver".into()),
            explicit => Ok(explicit),
        }
    }
    fn assess_risk(
        &mut self,
        task: &str,
        scope: TargetScope,
        context: &ProviderCallContext,
    ) -> Result<RiskAssessment, String>;
    fn plan(
        &mut self,
        task: &str,
        scope: TargetScope,
        mode: PlanMode,
        iteration: usize,
        context: &ProviderCallContext,
    ) -> Result<Vec<Action>, PlanningError>;
    fn execute(
        &mut self,
        action: &Action,
        scope: TargetScope,
        mode: ExecutionMode,
        authority: &ExecutionAuthority,
        context: &ProviderCallContext,
    ) -> Result<ActionResult, String>;
    fn verify(
        &mut self,
        task: &str,
        scope: TargetScope,
        evidence_refs: &[String],
        context: &ProviderCallContext,
    ) -> Verification;
}

#[derive(Clone, Debug)]
pub struct RunConfig {
    pub target_scope: TargetScope,
    pub max_execution_mode: ExecutionMode,
    pub authorization_ref: Option<String>,
    pub max_iterations: usize,
    pub max_actions: usize,
    pub repeated_state_limit: usize,
    pub provider_call_timeout: Duration,
    pub cancellation_token: CancellationToken,
    pub provider_error_policy: ProviderErrorPolicy,
    pub max_plan_retries: usize,
    pub max_provider_calls: usize,
    pub max_delegations: usize,
}

impl Default for RunConfig {
    fn default() -> Self {
        Self {
            target_scope: TargetScope::Project,
            max_execution_mode: ExecutionMode::LocalReversible,
            authorization_ref: None,
            max_iterations: 8,
            max_actions: 40,
            repeated_state_limit: 2,
            provider_call_timeout: DEFAULT_PROVIDER_CALL_TIMEOUT,
            cancellation_token: CancellationToken::new(),
            provider_error_policy: ProviderErrorPolicy::Redact,
            max_plan_retries: 1,
            max_provider_calls: DEFAULT_MAX_PROVIDER_CALLS,
            max_delegations: 0,
        }
    }
}

impl RunConfig {
    pub fn new(
        target_scope: TargetScope,
        max_execution_mode: ExecutionMode,
        authorization_ref: Option<String>,
    ) -> Result<Self, String> {
        if max_execution_mode >= ExecutionMode::SharedState
            && authorization_ref
                .as_deref()
                .is_none_or(|reference| reference.trim().is_empty())
        {
            return Err(
                "Shared-state and production execution require an explicit authorization reference"
                    .into(),
            );
        }
        Ok(Self {
            target_scope,
            max_execution_mode,
            authorization_ref,
            ..Self::default()
        })
    }

    fn validate(&self) -> Result<(), String> {
        if self.max_iterations == 0 || self.max_actions == 0 || self.repeated_state_limit == 0 {
            return Err(
                "Iteration, action, and repeated-state limits must be greater than zero".into(),
            );
        }
        if self.max_iterations > MAX_ITERATIONS
            || self.max_actions > MAX_ACTIONS
            || self.repeated_state_limit > MAX_REPEATED_STATES
        {
            return Err(format!(
                "Configured limits exceed engine ceilings of {MAX_ITERATIONS} iterations, {MAX_ACTIONS} actions, and {MAX_REPEATED_STATES} repeated states"
            ));
        }
        if self.provider_call_timeout.is_zero()
            || self.provider_call_timeout > MAX_PROVIDER_CALL_TIMEOUT
        {
            return Err(format!(
                "Provider call timeout must be greater than zero and no more than {} seconds",
                MAX_PROVIDER_CALL_TIMEOUT.as_secs()
            ));
        }
        if self.max_plan_retries > MAX_PLAN_RETRIES {
            return Err(format!(
                "Configured planning retry limit exceeds the engine ceiling of {MAX_PLAN_RETRIES}"
            ));
        }
        if self.max_provider_calls == 0 || self.max_provider_calls > MAX_PROVIDER_CALLS {
            return Err(format!(
                "Provider call budget must be greater than zero and no more than {MAX_PROVIDER_CALLS}"
            ));
        }
        if self.max_delegations > MAX_DELEGATIONS {
            return Err(format!(
                "Delegation budget cannot exceed the engine ceiling of {MAX_DELEGATIONS}"
            ));
        }
        if self.max_execution_mode >= ExecutionMode::SharedState
            && self
                .authorization_ref
                .as_deref()
                .is_none_or(|reference| reference.trim().is_empty())
        {
            return Err(
                "Shared-state and production execution require an explicit authorization reference"
                    .into(),
            );
        }
        Ok(())
    }
}

fn provider_error(config: &RunConfig, safe_message: &str, reason: &str) -> String {
    match config.provider_error_policy {
        ProviderErrorPolicy::Redact => safe_message.into(),
        ProviderErrorPolicy::Preserve => format!("{safe_message}: {reason}"),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RunStatus {
    Complete,
    Blocked(String),
    IterationLimit,
    ActionLimit,
    RepeatedState,
}

#[derive(Clone, Debug)]
pub struct RunReport {
    pub resolved_scope: TargetScope,
    pub risk_assessment: RiskAssessment,
    pub status: RunStatus,
    pub iterations: usize,
    pub actions_executed: usize,
    pub provider_calls: usize,
    pub delegations_started: usize,
    pub plan_modes: Vec<PlanMode>,
    pub execution_modes: Vec<ExecutionMode>,
    pub evidence_refs: Vec<String>,
}

impl RunReport {
    fn new(
        resolved_scope: TargetScope,
        risk_assessment: RiskAssessment,
        provider_calls: usize,
        delegations_started: usize,
    ) -> Self {
        Self {
            resolved_scope,
            risk_assessment,
            status: RunStatus::IterationLimit,
            iterations: 0,
            actions_executed: 0,
            provider_calls,
            delegations_started,
            plan_modes: Vec::new(),
            execution_modes: Vec::new(),
            evidence_refs: Vec::new(),
        }
    }
}

fn repeated(fingerprint: &str, states: &mut HashMap<String, usize>, limit: usize) -> bool {
    let count = states.entry(fingerprint.to_string()).or_default();
    *count += 1;
    *count >= limit
}

fn validate_action_plan(
    actions: &[Action],
    max_execution_mode: ExecutionMode,
) -> Result<(), String> {
    let mut action_ids = HashSet::with_capacity(actions.len());
    let mut idempotency_keys = HashSet::with_capacity(actions.len());
    for action in actions {
        if action.id.trim().is_empty() {
            return Err("Provider returned an action without a stable id".into());
        }
        if !action_ids.insert(action.id.as_str()) {
            return Err("Provider plan contains duplicate action ids".into());
        }
        if action.required_mode > max_execution_mode {
            return Err(
                "Provider plan includes an action above the authorized execution ceiling".into(),
            );
        }
        if action.required_mode > ExecutionMode::ReadOnly {
            let Some(key) = action.idempotency_key.as_deref() else {
                return Err(
                    "Provider returned a mutating action without an idempotency key".into(),
                );
            };
            if key.trim().is_empty() {
                return Err(
                    "Provider returned a mutating action without an idempotency key".into(),
                );
            }
            if !idempotency_keys.insert(key) {
                return Err("Provider plan contains duplicate idempotency keys".into());
            }
        }
    }
    Ok(())
}

fn invoke_provider<T>(
    config: &RunConfig,
    provider_calls: &mut usize,
    delegation_budget: &DelegationBudget,
    call: impl FnOnce(&ProviderCallContext) -> T,
) -> Result<T, String> {
    if config.cancellation_token.is_cancelled() {
        return Err("Runtime provider run was cancelled before call".into());
    }
    if *provider_calls >= config.max_provider_calls {
        return Err("Provider call budget exhausted".into());
    }
    *provider_calls += 1;
    let context = ProviderCallContext {
        deadline: Instant::now() + config.provider_call_timeout,
        cancellation: config.cancellation_token.clone(),
        delegation_budget: delegation_budget.clone(),
    };
    let result = call(&context);
    if context.is_cancelled() {
        return Err("Runtime provider call was cancelled".into());
    }
    if context.is_expired() {
        return Err("Runtime provider call exceeded deadline".into());
    }
    Ok(result)
}

pub fn run_auto<P: RuntimeProvider>(
    provider: &mut P,
    task: &str,
    config: RunConfig,
) -> Result<RunReport, String> {
    config.validate()?;
    let mut provider_calls = 0;
    let delegation_budget = DelegationBudget::new(config.max_delegations);
    let resolved_scope = match invoke_provider(
        &config,
        &mut provider_calls,
        &delegation_budget,
        |context| provider.resolve_scope(config.target_scope, context),
    ) {
        Err(error) => return Err(error),
        Ok(Err(reason)) => {
            return Err(provider_error(
                &config,
                "Runtime provider scope resolution failed",
                &reason,
            ));
        }
        Ok(Ok(scope)) => scope,
    };
    if resolved_scope == TargetScope::Auto {
        return Err("Runtime resolver must choose project or pc for auto scope".into());
    }
    if config.target_scope != TargetScope::Auto && resolved_scope != config.target_scope {
        return Err("Runtime resolver cannot change an explicitly selected scope".into());
    }
    let mut risk_assessment = match invoke_provider(
        &config,
        &mut provider_calls,
        &delegation_budget,
        |context| provider.assess_risk(task, resolved_scope, context),
    ) {
        Err(error) => return Err(error),
        Ok(Err(reason)) => {
            return Err(provider_error(
                &config,
                "Runtime provider risk assessment failed",
                &reason,
            ));
        }
        Ok(Ok(assessment)) => assessment,
    };
    if risk_assessment.uncertain && risk_assessment.tier < RiskTier::High {
        risk_assessment.tier = RiskTier::High;
    }
    let authority = ExecutionAuthority {
        ceiling: config.max_execution_mode,
        authorization_ref: config.authorization_ref.clone(),
    };
    let mut report = RunReport::new(
        resolved_scope,
        risk_assessment.clone(),
        provider_calls,
        delegation_budget.started(),
    );
    if !risk_assessment.evidence_ref.trim().is_empty() {
        report.evidence_refs.push(risk_assessment.evidence_ref);
    }
    let mut plan_mode = risk_assessment.tier.initial_plan_mode();
    let mut repeated_states = HashMap::new();
    let mut plan_retries = 0;

    for iteration in 1..=config.max_iterations {
        report.iterations = iteration;
        report.plan_modes.push(plan_mode);
        let plan_result = invoke_provider(
            &config,
            &mut provider_calls,
            &delegation_budget,
            |context| provider.plan(task, resolved_scope, plan_mode, iteration, context),
        );
        report.provider_calls = provider_calls;
        report.delegations_started = delegation_budget.started();
        let actions = match plan_result {
            Err(reason) => {
                report.status = RunStatus::Blocked(reason);
                return Ok(report);
            }
            Ok(Err(reason)) => {
                if reason.retry_disposition() == PlanningRetryDisposition::DoNotRetry {
                    report.status = RunStatus::Blocked(provider_error(
                        &config,
                        "Runtime provider planning failed",
                        reason.message(),
                    ));
                    return Ok(report);
                }
                if plan_retries >= config.max_plan_retries {
                    report.status = RunStatus::Blocked(provider_error(
                        &config,
                        "Runtime provider planning retry budget exhausted",
                        reason.message(),
                    ));
                    return Ok(report);
                }
                plan_retries += 1;
                if repeated(
                    &format!("plan-error:{}", reason.message()),
                    &mut repeated_states,
                    config.repeated_state_limit,
                ) {
                    report.status = RunStatus::Blocked(provider_error(
                        &config,
                        "Runtime provider planning failed",
                        reason.message(),
                    ));
                    return Ok(report);
                }
                plan_mode = PlanMode::Thorough;
                continue;
            }
            Ok(Ok(actions)) => actions,
        };
        if actions.is_empty() {
            if repeated(
                "empty-plan",
                &mut repeated_states,
                config.repeated_state_limit,
            ) {
                report.status = RunStatus::RepeatedState;
                return Ok(report);
            }
            plan_mode = PlanMode::Thorough;
            continue;
        }
        if actions.len() > config.max_actions.saturating_sub(report.actions_executed) {
            report.status = RunStatus::ActionLimit;
            return Ok(report);
        }
        if let Err(reason) = validate_action_plan(&actions, config.max_execution_mode) {
            report.status = RunStatus::Blocked(reason);
            return Ok(report);
        }
        let mut replan = false;
        for action in actions {
            if report.actions_executed >= config.max_actions {
                report.status = RunStatus::ActionLimit;
                return Ok(report);
            }

            let calls_before_action = provider_calls;
            let execution_result = invoke_provider(
                &config,
                &mut provider_calls,
                &delegation_budget,
                |context| {
                    provider.execute(
                        &action,
                        resolved_scope,
                        action.required_mode,
                        &authority,
                        context,
                    )
                },
            );
            report.provider_calls = provider_calls;
            report.delegations_started = delegation_budget.started();
            if provider_calls > calls_before_action {
                report.execution_modes.push(action.required_mode);
                report.actions_executed += 1;
            }
            match execution_result {
                Err(reason) => {
                    report.status = RunStatus::Blocked(reason);
                    return Ok(report);
                }
                Ok(Ok(ActionResult::Progress { evidence_ref, .. })) => {
                    if !evidence_ref.trim().is_empty() {
                        report.evidence_refs.push(evidence_ref);
                    }
                }
                Ok(Ok(ActionResult::NoProgress {
                    state_fingerprint, ..
                })) => {
                    if repeated(
                        &state_fingerprint,
                        &mut repeated_states,
                        config.repeated_state_limit,
                    ) {
                        report.status = RunStatus::RepeatedState;
                        return Ok(report);
                    }
                    plan_mode = PlanMode::Thorough;
                    replan = true;
                    break;
                }
                Ok(Ok(ActionResult::RequestReplan { reason })) => {
                    if repeated(
                        &format!("replan:{reason}"),
                        &mut repeated_states,
                        config.repeated_state_limit,
                    ) {
                        report.status = RunStatus::RepeatedState;
                        return Ok(report);
                    }
                    plan_mode = PlanMode::Thorough;
                    replan = true;
                    break;
                }
                Ok(Ok(ActionResult::NeedsApproval { reason })) => {
                    report.status = RunStatus::Blocked(provider_error(
                        &config,
                        "Human approval required",
                        &reason,
                    ));
                    return Ok(report);
                }
                Ok(Ok(ActionResult::Complete {
                    state_fingerprint: _,
                    evidence_ref,
                })) => {
                    if !evidence_ref.trim().is_empty() {
                        report.evidence_refs.push(evidence_ref);
                    }
                    break;
                }
                Ok(Err(reason)) => {
                    report.status = RunStatus::Blocked(provider_error(
                        &config,
                        "Execution provider failed",
                        &reason,
                    ));
                    return Ok(report);
                }
            }
        }
        if replan {
            continue;
        }

        let verification_result = invoke_provider(
            &config,
            &mut provider_calls,
            &delegation_budget,
            |context| provider.verify(task, resolved_scope, &report.evidence_refs, context),
        );
        report.provider_calls = provider_calls;
        report.delegations_started = delegation_budget.started();
        let verification = match verification_result {
            Ok(verification) => verification,
            Err(reason) => {
                report.status = RunStatus::Blocked(reason);
                return Ok(report);
            }
        };
        match verification {
            Verification::Satisfied => {
                report.status = RunStatus::Complete;
                return Ok(report);
            }
            Verification::Incomplete {
                state_fingerprint, ..
            } => {
                if repeated(
                    &state_fingerprint,
                    &mut repeated_states,
                    config.repeated_state_limit,
                ) {
                    report.status = RunStatus::RepeatedState;
                    return Ok(report);
                }
                plan_mode = PlanMode::Thorough;
            }
            Verification::Blocked { reason } => {
                report.status =
                    RunStatus::Blocked(provider_error(&config, "Verification blocked", &reason));
                return Ok(report);
            }
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[derive(Default)]
    struct FakeRuntime {
        resolved_scope: Option<TargetScope>,
        assessed_risk: RiskTier,
        assessed_risk_error: Option<String>,
        risk_uncertain: bool,
        scopes_seen: Vec<TargetScope>,
        plans: VecDeque<Result<Vec<Action>, PlanningError>>,
        results: VecDeque<Result<ActionResult, String>>,
        verifications: VecDeque<Verification>,
        plan_modes: Vec<PlanMode>,
        execution_modes: Vec<ExecutionMode>,
        authority_refs: Vec<Option<String>>,
        cancel_after_plan: Option<CancellationToken>,
        risk_delay: Duration,
        delegation_attempts: usize,
        delegation_outcomes: Vec<bool>,
    }

    impl RuntimeProvider for FakeRuntime {
        fn resolve_scope(
            &mut self,
            requested: TargetScope,
            _context: &ProviderCallContext,
        ) -> Result<TargetScope, String> {
            self.resolved_scope
                .or_else(|| (requested != TargetScope::Auto).then_some(requested))
                .ok_or("fixture needs an automatic scope".into())
        }

        fn assess_risk(
            &mut self,
            _task: &str,
            _scope: TargetScope,
            context: &ProviderCallContext,
        ) -> Result<RiskAssessment, String> {
            assert!(!context.should_stop());
            std::thread::sleep(self.risk_delay);
            if let Some(error) = self.assessed_risk_error.take() {
                return Err(error);
            }
            Ok(RiskAssessment {
                tier: self.assessed_risk,
                evidence_ref: "test:risk".into(),
                uncertain: self.risk_uncertain,
            })
        }

        fn plan(
            &mut self,
            _task: &str,
            scope: TargetScope,
            mode: PlanMode,
            _iteration: usize,
            context: &ProviderCallContext,
        ) -> Result<Vec<Action>, PlanningError> {
            self.scopes_seen.push(scope);
            self.plan_modes.push(mode);
            for _ in 0..self.delegation_attempts {
                self.delegation_outcomes
                    .push(context.try_start_delegation());
            }
            let result = self.plans.pop_front().unwrap_or_else(|| Ok(vec![]));
            if let Some(token) = &self.cancel_after_plan {
                token.cancel();
            }
            result
        }

        fn execute(
            &mut self,
            _action: &Action,
            scope: TargetScope,
            mode: ExecutionMode,
            authority: &ExecutionAuthority,
            _context: &ProviderCallContext,
        ) -> Result<ActionResult, String> {
            self.scopes_seen.push(scope);
            self.execution_modes.push(mode);
            self.authority_refs
                .push(authority.authorization_ref.clone());
            self.results.pop_front().unwrap_or_else(|| {
                Ok(ActionResult::NoProgress {
                    state_fingerprint: "empty".into(),
                    reason: "fixture has no result".into(),
                })
            })
        }

        fn verify(
            &mut self,
            _task: &str,
            scope: TargetScope,
            _evidence_refs: &[String],
            _context: &ProviderCallContext,
        ) -> Verification {
            self.scopes_seen.push(scope);
            self.verifications
                .pop_front()
                .unwrap_or(Verification::Incomplete {
                    state_fingerprint: "unverified".into(),
                    reason: "fixture has no verification".into(),
                })
        }
    }

    fn action(id: &str, mode: ExecutionMode) -> Action {
        Action {
            id: id.into(),
            description: format!("fixture action {id}"),
            required_mode: mode,
            idempotency_key: (mode > ExecutionMode::ReadOnly).then(|| format!("key:{id}")),
        }
    }

    #[test]
    fn auto_scope_resolves_once_and_routes_every_phase_through_that_scope() {
        let mut runtime = FakeRuntime {
            resolved_scope: Some(TargetScope::Pc),
            plans: [Ok(vec![action("inspect", ExecutionMode::ReadOnly)])].into(),
            results: [Ok(ActionResult::Complete {
                state_fingerprint: "done".into(),
                evidence_ref: "test:complete".into(),
            })]
            .into(),
            verifications: [Verification::Satisfied].into(),
            ..FakeRuntime::default()
        };
        let config = RunConfig {
            target_scope: TargetScope::Auto,
            ..RunConfig::default()
        };
        let report = run_auto(&mut runtime, "fixture task", config).unwrap();
        assert_eq!(report.resolved_scope, TargetScope::Pc);
        assert_eq!(report.provider_calls, 5);
        assert_eq!(
            runtime.scopes_seen,
            vec![TargetScope::Pc, TargetScope::Pc, TargetScope::Pc]
        );
    }

    #[test]
    fn selects_thorough_plan_mode_for_high_risk_work_without_raising_execution_authority() {
        let mut runtime = FakeRuntime {
            assessed_risk: RiskTier::High,
            plans: [Ok(vec![action("inspect", ExecutionMode::ReadOnly)])].into(),
            results: [Ok(ActionResult::Complete {
                state_fingerprint: "done".into(),
                evidence_ref: "test:done".into(),
            })]
            .into(),
            verifications: [Verification::Satisfied].into(),
            ..FakeRuntime::default()
        };
        let report =
            run_auto(&mut runtime, "fixture high-risk task", RunConfig::default()).unwrap();
        assert_eq!(report.risk_assessment.tier, RiskTier::High);
        assert_eq!(report.plan_modes, vec![PlanMode::Thorough]);
        assert_eq!(runtime.execution_modes, vec![ExecutionMode::ReadOnly]);
    }

    #[test]
    fn auto_switches_plan_mode_after_failed_verification_and_loops_until_verified() {
        let mut runtime = FakeRuntime {
            plans: [
                Ok(vec![action("first", ExecutionMode::LocalReversible)]),
                Ok(vec![action("second", ExecutionMode::ReadOnly)]),
            ]
            .into(),
            results: [
                Ok(ActionResult::Progress {
                    state_fingerprint: "state-1".into(),
                    evidence_ref: "test:first".into(),
                }),
                Ok(ActionResult::Complete {
                    state_fingerprint: "state-2".into(),
                    evidence_ref: "test:second".into(),
                }),
            ]
            .into(),
            verifications: [
                Verification::Incomplete {
                    state_fingerprint: "state-1".into(),
                    reason: "test fixture requires one more condition".into(),
                },
                Verification::Satisfied,
            ]
            .into(),
            ..FakeRuntime::default()
        };
        let report = run_auto(&mut runtime, "fixture task", RunConfig::default()).unwrap();
        assert_eq!(report.status, RunStatus::Complete);
        assert_eq!(report.provider_calls, 8);
        assert_eq!(
            runtime.plan_modes,
            vec![PlanMode::Iterative, PlanMode::Thorough]
        );
        assert_eq!(
            runtime.execution_modes,
            vec![ExecutionMode::LocalReversible, ExecutionMode::ReadOnly]
        );
        assert_eq!(report.iterations, 2);
    }

    #[test]
    fn auto_switches_execution_mode_only_within_the_declared_authority_ceiling() {
        let mut runtime = FakeRuntime {
            plans: [Ok(vec![
                action("inspect", ExecutionMode::ReadOnly),
                action("edit", ExecutionMode::LocalReversible),
            ])]
            .into(),
            results: [
                Ok(ActionResult::Progress {
                    state_fingerprint: "inspected".into(),
                    evidence_ref: "test:inspect".into(),
                }),
                Ok(ActionResult::Complete {
                    state_fingerprint: "edited".into(),
                    evidence_ref: "test:edit".into(),
                }),
            ]
            .into(),
            verifications: [Verification::Satisfied].into(),
            ..FakeRuntime::default()
        };
        let config = RunConfig {
            max_execution_mode: ExecutionMode::LocalReversible,
            ..RunConfig::default()
        };
        let report = run_auto(&mut runtime, "fixture task", config).unwrap();
        assert_eq!(report.status, RunStatus::Complete);
        assert_eq!(
            runtime.execution_modes,
            vec![ExecutionMode::ReadOnly, ExecutionMode::LocalReversible]
        );
    }

    #[test]
    fn uncertain_risk_assessment_escalates_planning_rigor() {
        let mut runtime = FakeRuntime {
            assessed_risk: RiskTier::Normal,
            risk_uncertain: true,
            plans: [Ok(vec![action("inspect", ExecutionMode::ReadOnly)])].into(),
            results: [Ok(ActionResult::Complete {
                state_fingerprint: "done".into(),
                evidence_ref: "test:done".into(),
            })]
            .into(),
            verifications: [Verification::Satisfied].into(),
            ..FakeRuntime::default()
        };
        let report =
            run_auto(&mut runtime, "fixture ambiguous task", RunConfig::default()).unwrap();
        assert!(report.risk_assessment.uncertain);
        assert_eq!(report.risk_assessment.tier, RiskTier::High);
        assert_eq!(runtime.plan_modes, vec![PlanMode::Thorough]);
    }

    #[test]
    fn production_risk_uses_thorough_planning_but_needs_a_separate_ceiling_grant() {
        let mut runtime = FakeRuntime {
            assessed_risk: RiskTier::Production,
            plans: [Ok(vec![action("release", ExecutionMode::Production)])].into(),
            ..FakeRuntime::default()
        };
        let report = run_auto(
            &mut runtime,
            "fixture production task",
            RunConfig::default(),
        )
        .unwrap();
        assert_eq!(report.risk_assessment.tier, RiskTier::Production);
        assert_eq!(runtime.plan_modes, vec![PlanMode::Thorough]);
        assert!(matches!(report.status, RunStatus::Blocked(_)));
        assert!(runtime.execution_modes.is_empty());
    }

    #[test]
    fn explicit_authorization_reference_is_forwarded_to_runtime_provider() {
        let mut runtime = FakeRuntime {
            plans: [Ok(vec![action("publish", ExecutionMode::SharedState)])].into(),
            results: [Ok(ActionResult::Complete {
                state_fingerprint: "published".into(),
                evidence_ref: "test:published".into(),
            })]
            .into(),
            verifications: [Verification::Satisfied].into(),
            ..FakeRuntime::default()
        };
        let config = RunConfig::new(
            TargetScope::Project,
            ExecutionMode::SharedState,
            Some("approval:ticket-42".into()),
        )
        .unwrap();
        let report = run_auto(&mut runtime, "fixture shared-state task", config).unwrap();
        assert_eq!(report.status, RunStatus::Complete);
        assert_eq!(
            runtime.authority_refs,
            vec![Some("approval:ticket-42".into())]
        );
    }

    #[test]
    fn human_approval_result_stops_the_iterator_without_retrying_around_the_gate() {
        let mut runtime = FakeRuntime {
            plans: [Ok(vec![action("publish", ExecutionMode::LocalReversible)])].into(),
            results: [Ok(ActionResult::NeedsApproval {
                reason: "external release".into(),
            })]
            .into(),
            ..FakeRuntime::default()
        };
        let report = run_auto(&mut runtime, "fixture task", RunConfig::default()).unwrap();
        assert_eq!(
            report.status,
            RunStatus::Blocked("Human approval required".into())
        );
        assert_eq!(report.iterations, 1);
        assert_eq!(runtime.execution_modes.len(), 1);
        assert!(runtime.verifications.is_empty());
    }

    #[test]
    fn config_rejects_limits_above_the_engine_hard_ceiling() {
        let config = RunConfig {
            max_iterations: usize::MAX,
            ..RunConfig::default()
        };
        assert!(run_auto(&mut FakeRuntime::default(), "fixture task", config).is_err());
    }

    #[test]
    fn provider_timeout_must_be_within_the_supported_range() {
        for timeout in [
            Duration::ZERO,
            MAX_PROVIDER_CALL_TIMEOUT + Duration::from_secs(1),
        ] {
            let config = RunConfig {
                provider_call_timeout: timeout,
                ..RunConfig::default()
            };
            assert!(run_auto(&mut FakeRuntime::default(), "fixture task", config).is_err());
        }
    }

    #[test]
    fn pre_cancelled_run_does_not_call_provider() {
        let token = CancellationToken::new();
        token.cancel();
        let config = RunConfig {
            cancellation_token: token,
            ..RunConfig::default()
        };
        let error = run_auto(&mut FakeRuntime::default(), "fixture task", config).unwrap_err();
        assert_eq!(error, "Runtime provider run was cancelled before call");
    }

    #[test]
    fn cancellation_after_plan_prevents_execution() {
        let token = CancellationToken::new();
        let mut runtime = FakeRuntime {
            plans: [Ok(vec![action("edit", ExecutionMode::LocalReversible)])].into(),
            cancel_after_plan: Some(token.clone()),
            ..FakeRuntime::default()
        };
        let config = RunConfig {
            cancellation_token: token,
            ..RunConfig::default()
        };
        let report = run_auto(&mut runtime, "fixture task", config).unwrap();
        assert_eq!(
            report.status,
            RunStatus::Blocked("Runtime provider call was cancelled".into())
        );
        assert_eq!(report.actions_executed, 0);
        assert!(runtime.execution_modes.is_empty());
    }

    #[test]
    fn late_provider_return_is_rejected_and_stops_the_run() {
        let mut runtime = FakeRuntime {
            risk_delay: Duration::from_millis(10),
            ..FakeRuntime::default()
        };
        let config = RunConfig {
            provider_call_timeout: Duration::from_millis(1),
            ..RunConfig::default()
        };
        let report = run_auto(&mut runtime, "fixture task", config).unwrap_err();
        assert_eq!(report, "Runtime provider call exceeded deadline");
        assert!(runtime.plan_modes.is_empty());
    }

    #[test]
    fn provider_errors_are_redacted_by_default() {
        let sensitive = "provider response contained token=fixture-secret";
        let mut runtime = FakeRuntime {
            assessed_risk_error: Some(sensitive.into()),
            ..FakeRuntime::default()
        };

        let error = run_auto(&mut runtime, "fixture task", RunConfig::default()).unwrap_err();

        assert_eq!(error, "Runtime provider risk assessment failed");
        assert!(!error.contains("fixture-secret"));
    }

    #[test]
    fn planning_and_action_provider_errors_are_redacted_in_reports() {
        let sensitive = "token=fixture-secret";
        let mut planner = FakeRuntime {
            plans: [Err(sensitive.into())].into(),
            ..FakeRuntime::default()
        };
        let config = RunConfig {
            max_iterations: 1,
            repeated_state_limit: 1,
            ..RunConfig::default()
        };
        let plan_report = run_auto(&mut planner, "fixture task", config).unwrap();
        assert_eq!(
            plan_report.status,
            RunStatus::Blocked("Runtime provider planning failed".into())
        );
        assert_eq!(planner.plan_modes, vec![PlanMode::Iterative]);

        let mut executor = FakeRuntime {
            plans: [Ok(vec![action("edit", ExecutionMode::LocalReversible)])].into(),
            results: [Err(sensitive.into())].into(),
            ..FakeRuntime::default()
        };
        let action_report = run_auto(&mut executor, "fixture task", RunConfig::default()).unwrap();
        assert_eq!(
            action_report.status,
            RunStatus::Blocked("Execution provider failed".into())
        );
        assert!(!format!("{:?}", action_report.status).contains("fixture-secret"));
    }

    #[test]
    fn provider_errors_can_be_preserved_only_with_explicit_diagnostic_policy() {
        let mut runtime = FakeRuntime {
            assessed_risk_error: Some("diagnostic detail".into()),
            ..FakeRuntime::default()
        };
        let config = RunConfig {
            provider_error_policy: ProviderErrorPolicy::Preserve,
            ..RunConfig::default()
        };

        let error = run_auto(&mut runtime, "fixture task", config).unwrap_err();

        assert_eq!(
            error,
            "Runtime provider risk assessment failed: diagnostic detail"
        );
    }

    #[test]
    fn verification_errors_are_redacted_in_the_report() {
        let mut runtime = FakeRuntime {
            plans: [Ok(vec![action("inspect", ExecutionMode::ReadOnly)])].into(),
            results: [Ok(ActionResult::Progress {
                state_fingerprint: "inspected".into(),
                evidence_ref: "test:inspect".into(),
            })]
            .into(),
            verifications: [Verification::Blocked {
                reason: "credential=fixture-secret".into(),
            }]
            .into(),
            ..FakeRuntime::default()
        };

        let report = run_auto(&mut runtime, "fixture task", RunConfig::default()).unwrap();

        assert_eq!(
            report.status,
            RunStatus::Blocked("Verification blocked".into())
        );
        assert!(!format!("{:?}", report.status).contains("fixture-secret"));
    }

    #[test]
    fn explicitly_safe_planning_error_is_retried_once_in_thorough_mode() {
        let mut runtime = FakeRuntime {
            plans: [
                Err(PlanningError::safe_to_retry("transient provider issue")),
                Ok(vec![action("inspect", ExecutionMode::ReadOnly)]),
            ]
            .into(),
            results: [Ok(ActionResult::Complete {
                state_fingerprint: "done".into(),
                evidence_ref: "test:done".into(),
            })]
            .into(),
            verifications: [Verification::Satisfied].into(),
            ..FakeRuntime::default()
        };

        let report = run_auto(&mut runtime, "fixture task", RunConfig::default()).unwrap();

        assert_eq!(report.status, RunStatus::Complete);
        assert_eq!(report.provider_calls, 6);
        assert_eq!(
            runtime.plan_modes,
            vec![PlanMode::Iterative, PlanMode::Thorough]
        );
    }

    #[test]
    fn safe_planning_retries_obey_the_per_run_retry_budget() {
        let mut runtime = FakeRuntime {
            plans: [
                Err(PlanningError::safe_to_retry("temporary issue one")),
                Err(PlanningError::safe_to_retry("temporary issue two")),
                Ok(vec![action("inspect", ExecutionMode::ReadOnly)]),
            ]
            .into(),
            ..FakeRuntime::default()
        };

        let report = run_auto(&mut runtime, "fixture task", RunConfig::default()).unwrap();

        assert_eq!(
            report.status,
            RunStatus::Blocked("Runtime provider planning retry budget exhausted".into())
        );
        assert_eq!(runtime.plan_modes.len(), 2);
        assert!(runtime.execution_modes.is_empty());
    }

    #[test]
    fn planning_retry_limit_cannot_exceed_the_engine_ceiling() {
        let config = RunConfig {
            max_plan_retries: MAX_PLAN_RETRIES + 1,
            ..RunConfig::default()
        };

        assert!(run_auto(&mut FakeRuntime::default(), "fixture task", config).is_err());
    }

    #[test]
    fn provider_call_budget_stops_before_dispatching_an_action() {
        let mut runtime = FakeRuntime {
            plans: [Ok(vec![action("edit", ExecutionMode::LocalReversible)])].into(),
            results: [Ok(ActionResult::Complete {
                state_fingerprint: "done".into(),
                evidence_ref: "test:done".into(),
            })]
            .into(),
            ..FakeRuntime::default()
        };
        let config = RunConfig {
            max_provider_calls: 3,
            ..RunConfig::default()
        };

        let report = run_auto(&mut runtime, "fixture task", config).unwrap();

        assert_eq!(
            report.status,
            RunStatus::Blocked("Provider call budget exhausted".into())
        );
        assert_eq!(report.provider_calls, 3);
        assert_eq!(report.actions_executed, 0);
        assert!(runtime.execution_modes.is_empty());
    }

    #[test]
    fn provider_call_budget_rejects_zero_and_values_above_the_ceiling() {
        for max_provider_calls in [0, MAX_PROVIDER_CALLS + 1] {
            let config = RunConfig {
                max_provider_calls,
                ..RunConfig::default()
            };

            assert!(run_auto(&mut FakeRuntime::default(), "fixture task", config).is_err());
        }
    }

    #[test]
    fn delegation_budget_is_shared_and_defaults_to_disabled() {
        let mut limited_runtime = FakeRuntime {
            delegation_attempts: 1,
            plans: [
                Ok(vec![action("inspect-one", ExecutionMode::ReadOnly)]),
                Ok(vec![action("inspect-two", ExecutionMode::ReadOnly)]),
            ]
            .into(),
            results: [
                Ok(ActionResult::NoProgress {
                    state_fingerprint: "state-one".into(),
                    reason: "replan fixture".into(),
                }),
                Ok(ActionResult::Complete {
                    state_fingerprint: "done".into(),
                    evidence_ref: "test:done".into(),
                }),
            ]
            .into(),
            verifications: [Verification::Satisfied].into(),
            ..FakeRuntime::default()
        };
        let config = RunConfig {
            max_delegations: 1,
            ..RunConfig::default()
        };

        let report = run_auto(&mut limited_runtime, "fixture task", config).unwrap();

        assert_eq!(report.status, RunStatus::Complete);
        assert_eq!(limited_runtime.delegation_outcomes, vec![true, false]);
        assert_eq!(report.delegations_started, 1);

        let mut disabled_runtime = FakeRuntime {
            delegation_attempts: 1,
            plans: [Ok(vec![action("inspect", ExecutionMode::ReadOnly)])].into(),
            results: [Ok(ActionResult::Complete {
                state_fingerprint: "done".into(),
                evidence_ref: "test:done".into(),
            })]
            .into(),
            verifications: [Verification::Satisfied].into(),
            ..FakeRuntime::default()
        };

        let report = run_auto(&mut disabled_runtime, "fixture task", RunConfig::default()).unwrap();

        assert_eq!(disabled_runtime.delegation_outcomes, vec![false]);
        assert_eq!(report.delegations_started, 0);
    }

    #[test]
    fn concurrent_delegation_reservations_cannot_exceed_the_budget() {
        let budget = DelegationBudget::new(4);
        let handles: Vec<_> = (0..16)
            .map(|_| {
                let budget = budget.clone();
                std::thread::spawn(move || budget.try_start())
            })
            .collect();

        let successful_reservations = handles
            .into_iter()
            .map(|handle| handle.join().expect("fixture thread should finish"))
            .filter(|started| *started)
            .count();

        assert_eq!(successful_reservations, 4);
        assert_eq!(budget.started(), 4);
    }

    #[test]
    fn delegation_budget_cannot_exceed_the_engine_ceiling() {
        let config = RunConfig {
            max_delegations: MAX_DELEGATIONS + 1,
            ..RunConfig::default()
        };

        assert!(run_auto(&mut FakeRuntime::default(), "fixture task", config).is_err());
    }

    #[test]
    fn action_budget_rejects_an_oversized_plan_before_any_action_is_called() {
        let mut runtime = FakeRuntime {
            plans: [Ok(vec![
                action("one", ExecutionMode::ReadOnly),
                action("two", ExecutionMode::ReadOnly),
            ])]
            .into(),
            results: [Ok(ActionResult::Progress {
                state_fingerprint: "s1".into(),
                evidence_ref: "test:s1".into(),
            })]
            .into(),
            ..FakeRuntime::default()
        };
        let config = RunConfig {
            max_actions: 1,
            ..RunConfig::default()
        };
        let report = run_auto(&mut runtime, "fixture task", config).unwrap();
        assert_eq!(report.status, RunStatus::ActionLimit);
        assert_eq!(report.actions_executed, 0);
        assert!(runtime.execution_modes.is_empty());
    }

    #[test]
    fn later_plan_must_fit_the_remaining_action_budget() {
        let mut runtime = FakeRuntime {
            plans: [
                Ok(vec![action("first", ExecutionMode::ReadOnly)]),
                Ok(vec![
                    action("second", ExecutionMode::ReadOnly),
                    action("third", ExecutionMode::ReadOnly),
                ]),
            ]
            .into(),
            results: [Ok(ActionResult::Progress {
                state_fingerprint: "after-first".into(),
                evidence_ref: "test:first".into(),
            })]
            .into(),
            verifications: [Verification::Incomplete {
                state_fingerprint: "verified-first".into(),
                reason: "continue".into(),
            }]
            .into(),
            ..FakeRuntime::default()
        };
        let config = RunConfig {
            max_actions: 2,
            ..RunConfig::default()
        };

        let report = run_auto(&mut runtime, "fixture task", config).unwrap();

        assert_eq!(report.status, RunStatus::ActionLimit);
        assert_eq!(report.actions_executed, 1);
        assert_eq!(runtime.execution_modes, vec![ExecutionMode::ReadOnly]);
    }

    #[test]
    fn later_action_above_authority_ceiling_blocks_the_whole_plan_before_execution() {
        let mut runtime = FakeRuntime {
            plans: [Ok(vec![
                action("inspect", ExecutionMode::ReadOnly),
                action("publish", ExecutionMode::Production),
            ])]
            .into(),
            ..FakeRuntime::default()
        };

        let report = run_auto(&mut runtime, "fixture task", RunConfig::default()).unwrap();

        assert!(matches!(report.status, RunStatus::Blocked(_)));
        assert_eq!(report.actions_executed, 0);
        assert!(runtime.execution_modes.is_empty());
    }

    #[test]
    fn later_mutating_action_without_idempotency_key_blocks_the_whole_plan() {
        let mut unsafe_action = action("edit", ExecutionMode::LocalReversible);
        unsafe_action.idempotency_key = None;
        let mut runtime = FakeRuntime {
            plans: [Ok(vec![
                action("inspect", ExecutionMode::ReadOnly),
                unsafe_action,
            ])]
            .into(),
            ..FakeRuntime::default()
        };

        let report = run_auto(&mut runtime, "fixture task", RunConfig::default()).unwrap();

        assert!(matches!(report.status, RunStatus::Blocked(_)));
        assert_eq!(report.actions_executed, 0);
        assert!(runtime.execution_modes.is_empty());
    }

    #[test]
    fn duplicate_idempotency_keys_block_the_whole_plan_before_execution() {
        let mut first = action("write-one", ExecutionMode::LocalReversible);
        let mut second = action("write-two", ExecutionMode::LocalReversible);
        first.idempotency_key = Some("same-key".into());
        second.idempotency_key = Some("same-key".into());
        let mut runtime = FakeRuntime {
            plans: [Ok(vec![first, second])].into(),
            results: [
                Ok(ActionResult::Progress {
                    state_fingerprint: "one".into(),
                    evidence_ref: "test:one".into(),
                }),
                Ok(ActionResult::Progress {
                    state_fingerprint: "two".into(),
                    evidence_ref: "test:two".into(),
                }),
            ]
            .into(),
            verifications: [Verification::Satisfied].into(),
            ..FakeRuntime::default()
        };

        let report = run_auto(&mut runtime, "fixture task", RunConfig::default()).unwrap();

        assert!(matches!(report.status, RunStatus::Blocked(_)));
        assert_eq!(report.actions_executed, 0);
        assert!(runtime.execution_modes.is_empty());
    }

    #[test]
    fn duplicate_action_ids_block_the_whole_plan_before_execution() {
        let mut runtime = FakeRuntime {
            plans: [Ok(vec![
                action("same-id", ExecutionMode::ReadOnly),
                action("same-id", ExecutionMode::ReadOnly),
            ])]
            .into(),
            ..FakeRuntime::default()
        };

        let report = run_auto(&mut runtime, "fixture task", RunConfig::default()).unwrap();

        assert!(matches!(report.status, RunStatus::Blocked(_)));
        assert_eq!(report.actions_executed, 0);
        assert!(runtime.execution_modes.is_empty());
    }

    #[test]
    fn refuses_shared_state_without_explicit_authorization_reference() {
        assert!(RunConfig::new(TargetScope::Project, ExecutionMode::SharedState, None).is_err());
        assert!(RunConfig::new(TargetScope::Project, ExecutionMode::Production, None).is_err());
    }

    #[test]
    fn mutating_action_without_idempotency_key_is_blocked_before_execution() {
        let mut runtime = FakeRuntime {
            plans: [Ok(vec![Action {
                id: "edit".into(),
                description: "mutate fixture".into(),
                required_mode: ExecutionMode::LocalReversible,
                idempotency_key: None,
            }])]
            .into(),
            ..FakeRuntime::default()
        };
        let report = run_auto(&mut runtime, "fixture task", RunConfig::default()).unwrap();
        assert!(matches!(report.status, RunStatus::Blocked(_)));
        assert!(runtime.execution_modes.is_empty());
    }

    #[test]
    fn action_above_authority_ceiling_is_blocked_before_execution() {
        let mut runtime = FakeRuntime {
            plans: [Ok(vec![action("publish", ExecutionMode::SharedState)])].into(),
            ..FakeRuntime::default()
        };
        let report = run_auto(&mut runtime, "fixture task", RunConfig::default()).unwrap();
        assert!(matches!(report.status, RunStatus::Blocked(_)));
        assert!(runtime.execution_modes.is_empty());
    }

    #[test]
    fn stops_when_repeated_state_fingerprint_reaches_limit() {
        let mut runtime = FakeRuntime {
            plans: [
                Ok(vec![action("inspect", ExecutionMode::ReadOnly)]),
                Ok(vec![action("inspect", ExecutionMode::ReadOnly)]),
            ]
            .into(),
            results: [
                Ok(ActionResult::NoProgress {
                    state_fingerprint: "same-state".into(),
                    reason: "no changed evidence".into(),
                }),
                Ok(ActionResult::NoProgress {
                    state_fingerprint: "same-state".into(),
                    reason: "no changed evidence".into(),
                }),
            ]
            .into(),
            ..FakeRuntime::default()
        };
        let report = run_auto(&mut runtime, "fixture task", RunConfig::default()).unwrap();
        assert_eq!(report.status, RunStatus::RepeatedState);
        assert_eq!(report.iterations, 2);
    }

    #[test]
    fn iteration_budget_is_a_hard_stop_for_the_autonomous_loop() {
        let mut runtime = FakeRuntime {
            plans: [
                Ok(vec![action("inspect", ExecutionMode::ReadOnly)]),
                Ok(vec![action("inspect", ExecutionMode::ReadOnly)]),
            ]
            .into(),
            results: [
                Ok(ActionResult::Progress {
                    state_fingerprint: "state-1".into(),
                    evidence_ref: "test:one".into(),
                }),
                Ok(ActionResult::Progress {
                    state_fingerprint: "state-2".into(),
                    evidence_ref: "test:two".into(),
                }),
            ]
            .into(),
            verifications: [
                Verification::Incomplete {
                    state_fingerprint: "state-1".into(),
                    reason: "continue".into(),
                },
                Verification::Incomplete {
                    state_fingerprint: "state-2".into(),
                    reason: "continue".into(),
                },
            ]
            .into(),
            ..FakeRuntime::default()
        };
        let config = RunConfig {
            max_iterations: 2,
            ..RunConfig::default()
        };
        let report = run_auto(&mut runtime, "fixture task", config).unwrap();
        assert_eq!(report.status, RunStatus::IterationLimit);
        assert_eq!(report.iterations, 2);
    }
}
