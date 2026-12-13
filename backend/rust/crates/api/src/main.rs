use weld_engineering_domain::VerificationStatus;

fn main() {
    let status = VerificationStatus::default_for_new_record();
    println!("weld-engineering-api phase-0 foundation (default verification: {status:?})");
}

#[cfg(test)]
mod tests {
    use weld_engineering_domain::VerificationStatus;

    #[test]
    fn api_depends_on_domain() {
        assert!(!VerificationStatus::Unverified.is_accepted_engineering_fact());
    }
}
