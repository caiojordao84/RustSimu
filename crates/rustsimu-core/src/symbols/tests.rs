use super::*;

#[test]
fn test_contact_kind_and_no_phantom_types() {
    // Contatos instantâneos válidos (incluindo CON 7003)
    assert_eq!(detect_contact_kind(7000, &[]), Some(ContactKind::NO));
    assert_eq!(detect_contact_kind(7001, &[]), Some(ContactKind::NC));
    assert_eq!(detect_contact_kind(7002, &[]), Some(ContactKind::Double));
    assert_eq!(
        detect_contact_kind(7003, &[]),
        Some(ContactKind::Changeover)
    );

    // Contatos temporizados válidos (On-Delay e Off-Delay, incluindo CON 7007)
    assert_eq!(detect_contact_kind(7004, &[]), Some(ContactKind::TimedNO));
    assert_eq!(detect_contact_kind(7005, &[]), Some(ContactKind::TimedNC));
    assert_eq!(
        detect_contact_kind(7006, &[]),
        Some(ContactKind::TimedDouble)
    );
    assert_eq!(
        detect_contact_kind(7007, &[]),
        Some(ContactKind::TimedChangeover)
    );
    assert_eq!(detect_contact_kind(7008, &[]), Some(ContactKind::TimedNO));
    assert_eq!(detect_contact_kind(7009, &[]), Some(ContactKind::TimedNC));

    // Comutador SPDT válido de botão
    assert_eq!(
        detect_contact_kind(8003, &[]),
        Some(ContactKind::Changeover)
    );
}

#[test]
fn test_apparatus_role_and_no_phantom_types() {
    assert_eq!(
        classify_apparatus_role(7000),
        ApparatusRole::AuxiliaryContact
    );
    assert_eq!(
        classify_apparatus_role(7001),
        ApparatusRole::AuxiliaryContact
    );
    assert_eq!(
        classify_apparatus_role(7002),
        ApparatusRole::AuxiliaryContact
    );
    assert_eq!(
        classify_apparatus_role(7003),
        ApparatusRole::AuxiliaryContact
    );

    assert_eq!(classify_apparatus_role(7004), ApparatusRole::TimedContact);
    assert_eq!(classify_apparatus_role(7005), ApparatusRole::TimedContact);
    assert_eq!(classify_apparatus_role(7006), ApparatusRole::TimedContact);
    assert_eq!(classify_apparatus_role(7007), ApparatusRole::TimedContact);
    assert_eq!(classify_apparatus_role(7008), ApparatusRole::TimedContact);
    assert_eq!(classify_apparatus_role(7009), ApparatusRole::TimedContact);
}
