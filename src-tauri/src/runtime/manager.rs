use super::models::RuntimeInstallState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeError {
    InvalidTransition { from: RuntimeInstallState, to: RuntimeInstallState },
    UnsupportedHost(String),
    Provider(String),
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidTransition { from, to } => write!(formatter, "Invalid runtime state transition: {from:?} -> {to:?}"),
            Self::UnsupportedHost(message) | Self::Provider(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for RuntimeError {}

pub fn transition(current: RuntimeInstallState, next: RuntimeInstallState) -> Result<RuntimeInstallState, RuntimeError> {
    use RuntimeInstallState::*;
    let allowed = matches!(
        (&current, &next),
        (Available, Downloading)
            | (Downloading, Verifying) | (Downloading, Failed)
            | (Verifying, Extracting) | (Verifying, Failed)
            | (Extracting, Checking) | (Extracting, Failed)
            | (Checking, Installed) | (Checking, Failed)
            | (Installed, Updating) | (Installed, Removing) | (Installed, Unhealthy)
            | (Updating, Downloading) | (Updating, Failed)
            | (Removing, Available) | (Removing, Failed)
            | (Unhealthy, Removing) | (Unhealthy, Updating)
            | (Failed, Available) | (Failed, Downloading)
    );
    if allowed { Ok(next) } else { Err(RuntimeError::InvalidTransition { from: current, to: next }) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permits_install_lifecycle() {
        let mut state = RuntimeInstallState::Available;
        for next in [RuntimeInstallState::Downloading, RuntimeInstallState::Verifying, RuntimeInstallState::Extracting, RuntimeInstallState::Checking, RuntimeInstallState::Installed] {
            state = transition(state, next).unwrap();
        }
        assert_eq!(state, RuntimeInstallState::Installed);
    }

    #[test]
    fn rejects_skipping_verification() {
        let error = transition(RuntimeInstallState::Downloading, RuntimeInstallState::Installed).unwrap_err();
        assert!(matches!(error, RuntimeError::InvalidTransition { .. }));
    }

    #[test]
    fn failed_install_can_be_retried() {
        assert_eq!(transition(RuntimeInstallState::Failed, RuntimeInstallState::Downloading).unwrap(), RuntimeInstallState::Downloading);
    }
}
