#[path = "../../fuzz/src/lib.rs"]
mod recipes;
#[test]
fn generated_read_and_relationship_seeds() {
    for seed in 0..128u8 {
        let input = (0..64).map(|i| seed.wrapping_mul(17).wrapping_add(i)).collect::<Vec<_>>();
        recipes::exercise_read(&input);
        recipes::exercise_relationships(&input);
    }
    for input in [b"".as_slice(), b"{", br#"{"type":"excalidraw","version":2,"elements":[]}"#] {
        recipes::exercise_read(input);
    }
}
#[test]
fn recipe_has_a_verified_valid_seed() {
    let result = recipes::seed_document();
    assert_eq!(result.pages.get(0).unwrap().shapes.len(), 1);
}
