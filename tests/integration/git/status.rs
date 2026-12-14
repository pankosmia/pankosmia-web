use crate::common::{copy_repo, make_client, repo_status};
use serial_test::serial;

#[test]
#[serial]
fn status() {
    let client = make_client();
    copy_repo("fr_psle", "_local_/_local_");

    // No changes
    let status = repo_status(&client, "_local_/_local_/fr_psle");
    assert_eq!(status.as_array().expect("status as array").len(), 0);
}
