use age::DecryptError;

#[test]
fn diagnostics() {
    assert_eq!(
        DecryptError::NoMatchingKeys.to_string(),
        "No matching keys found"
    );

    #[cfg(not(feature = "i18n"))]
    assert_eq!(
        DecryptError::ExcessiveWork {
            required: 11,
            target: 8
        }
        .to_string(),
        "Excessive work parameter for passphrase.\nDecryption would take around 8 seconds."
    );

    // Run in a separate integration test binary because the locale is global.
    #[cfg(feature = "i18n")]
    {
        age::localizer().select(&["fr".parse().unwrap()]).unwrap();
        assert_ne!(
            DecryptError::NoMatchingKeys.to_string(),
            "No matching keys found"
        );
    }
}
