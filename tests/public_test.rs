use rust_template::*;

#[test]
fn test_add_two() {
    assert_eq!(add_two(1), 3);
    assert_eq!(add_two(i32::MAX), i32::MAX);
}
