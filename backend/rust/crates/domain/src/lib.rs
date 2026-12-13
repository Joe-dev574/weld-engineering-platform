//! Core engineering classifications for the weld engineering platform.
//!
//! Full entities (project, weld, material, procedure) are introduced in later
//! phases. These types encode constitution rules that must not drift:
//! specified versus actual, original versus normalized, and verification state.

/// How an engineering value was obtained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueClassification {
    Specified,
    Measured,
    Calculated,
    Estimated,
    Unknown,
}

/// Human or system verification state for a datapoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VerificationStatus {
    Unverified,
    Verified,
    Conflicting,
}

/// Origin of a stored value relative to procedure versus production.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueRole {
    Specified,
    Actual,
    Calculated,
    Estimated,
    Unknown,
}

/// Synchronization state for a locally captured record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SyncStatus {
    Pending,
    Uploading,
    Uploaded,
    Verified,
    AttentionRequired,
}

impl ValueClassification {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Specified => "specified",
            Self::Measured => "measured",
            Self::Calculated => "calculated",
            Self::Estimated => "estimated",
            Self::Unknown => "unknown",
        }
    }
}

impl VerificationStatus {
    /// Extracted or calculated values start unverified.
    pub const fn default_for_new_record() -> Self {
        Self::Unverified
    }

    pub fn is_accepted_engineering_fact(self) -> bool {
        matches!(self, Self::Verified)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_records_are_unverified() {
        assert_eq!(
            VerificationStatus::default_for_new_record(),
            VerificationStatus::Unverified
        );
    }

    #[test]
    fn only_verified_status_is_accepted_fact() {
        assert!(VerificationStatus::Verified.is_accepted_engineering_fact());
        assert!(!VerificationStatus::Unverified.is_accepted_engineering_fact());
        assert!(!VerificationStatus::Conflicting.is_accepted_engineering_fact());
    }

    #[test]
    fn specified_and_actual_roles_are_distinct() {
        assert_ne!(ValueRole::Specified, ValueRole::Actual);
    }
}
