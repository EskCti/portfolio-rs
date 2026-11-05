use migration_tool::LegacyCredentialMapper;

const BCRYPT_HASH: &str = "$2y$10$abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQ";

#[test]
fn maps_legacy_credential() {
    let credential = LegacyCredentialMapper::map("Admin@Example.com", BCRYPT_HASH).unwrap();
    assert_eq!(credential.email.value(), "admin@example.com");
    assert!(credential.password_hash.is_legacy_bcrypt());
}
