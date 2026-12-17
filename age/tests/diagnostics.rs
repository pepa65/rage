use age::DecryptError;

#[test]
fn diagnostics() {
    assert_eq!(
        DecryptError::NoMatchingKeys.to_string(),
        "No matching keys found"
    );

    assert_eq!(
        DecryptError::ExcessiveWork {
            required: 11,
            target: 8
        }
        .to_string(),
        "Excessive work parameter for passphrase.\nDecryption would take around 8 seconds."
    );
}
