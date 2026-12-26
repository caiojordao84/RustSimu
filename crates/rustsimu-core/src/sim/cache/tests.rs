use super::*;

#[test]
fn test_topology_hash_sensitivity() {
    let item1 = SchematicItem::new_wire(1, 4000, 10, 10, 100, 10);

    let hash1 = NetworkCache::compute_topology_hash(std::slice::from_ref(&item1));

    // Modifica coordenada -> hash deve mudar
    let item2 = SchematicItem::new_wire(1, 4000, 10, 10, 120, 10);
    let hash2 = NetworkCache::compute_topology_hash(std::slice::from_ref(&item2));
    assert_ne!(hash1, hash2);

    // Altera tag não-geométrica -> hash topológico permanece idêntico
    let mut item3 = item1.clone();
    item3.tag = "KM1".to_string();
    let hash3 = NetworkCache::compute_topology_hash(std::slice::from_ref(&item3));
    assert_eq!(hash1, hash3);
}

#[test]
fn test_network_cache_hit_and_reuse() {
    let mut sim = SimState::default();
    let item = SchematicItem::new_wire(1, 4000, 0, 0, 10, 0);

    let g1 = NetworkCache::get_or_build(std::slice::from_ref(&item), &mut sim);
    let g2 = NetworkCache::get_or_build(std::slice::from_ref(&item), &mut sim);

    // Deve retornar o mesmo Arc (ponteiro idêntico no cache)
    assert!(Arc::ptr_eq(&g1, &g2));

    // Invalidação
    sim.reset();
    assert!(sim.network_cache.is_none());
}
