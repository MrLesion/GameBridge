use crate::runtime::{manager::{transition, RuntimeError}, models::{RuntimeInstallState, RuntimeInstallation}};

/// Deterministic development provider. It never downloads or executes runtime binaries.
#[derive(Debug, Default, Clone)]
pub struct MockRuntimeProvider;

impl MockRuntimeProvider {
    pub const PROVIDER_ID: &'static str = "mock";

    pub fn install(&self, runtime_id: &str, version: &str, should_fail: bool) -> Result<RuntimeInstallation, RuntimeError> {
        let mut state = RuntimeInstallState::Available;
        for next in [RuntimeInstallState::Downloading, RuntimeInstallState::Verifying, RuntimeInstallState::Extracting, RuntimeInstallState::Checking] {
            state = transition(state, next)?;
            if should_fail && state == RuntimeInstallState::Extracting {
                state = transition(state, RuntimeInstallState::Failed)?;
                return Err(RuntimeError::Provider(format!("Mock installation failed for '{runtime_id}' during extraction (simulated). State: {state:?}.")));
            }
        }
        state = transition(state, RuntimeInstallState::Installed)?;
        Ok(RuntimeInstallation {
            runtime_id: runtime_id.to_string(),
            provider_id: Self::PROVIDER_ID.to_string(),
            version: version.to_string(),
            install_path: format!("<mock-runtime>/{runtime_id}/{version}"),
            state,
            is_mock: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_explicitly_marked_mock_installation() {
        let installation = MockRuntimeProvider.install("wine", "test-1", false).unwrap();
        assert!(installation.is_mock);
        assert_eq!(installation.state, RuntimeInstallState::Installed);
        assert_eq!(installation.provider_id, "mock");
    }

    #[test]
    fn reports_simulated_failure_without_registration() {
        let result = MockRuntimeProvider.install("wine", "test-1", true);
        assert!(result.unwrap_err().to_string().contains("simulated"));
    }
}
