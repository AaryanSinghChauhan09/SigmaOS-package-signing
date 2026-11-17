// Integration tests for SigmaOS-package-signing

use sigmaos_package_signing::PackageSigner;

#[test]
fn test_sign_and_verify_roundtrip() {
    // Arrange
    let mut signer = PackageSigner::new();
    signer.add_key("testkey", vec![42, 43, 44, 45]);
    let data = b"test package data";

    // Act
    let sig = signer.sign(data, "testkey").unwrap();
    let result = signer.verify(data, &sig);

    // Assert
    assert!(result.is_ok());
}
