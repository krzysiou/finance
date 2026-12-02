use finance_lib::storage::paths::*;

#[test]
fn data_dir_follows_override_and_defaults_to_dot_finance() {
    std::env::set_var("FINANCE_HOME", "/tmp/finance-test-home");
    assert_eq!(
        data_dir(),
        std::path::PathBuf::from("/tmp/finance-test-home")
    );
    assert_eq!(
        database_path(),
        std::path::PathBuf::from("/tmp/finance-test-home/finance.db")
    );

    std::env::remove_var("FINANCE_HOME");
    assert!(data_dir().ends_with(".finance"));
}
