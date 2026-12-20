// Inspired by https://rustprojectprimer.com/testing/property.html

use test_strategy::proptest;

fn silly_sort(mut input: Vec<u16>) -> Vec<u16> {
    /* Incorrect. Duplicate values issue found by property testing
    let mut output = Vec::new();
    while let Some(value) = input.iter().min().copied() {
        input.retain(|v| v != &value);
        output.push(value);
    }
    output
    */

    let mut output = Vec::new();
    while let Some(value) = input.iter().min().copied() {
        let count = input.iter().filter(|v| *v == &value).count();
        input.retain(|v| v != &value);
        for _ in 0..count {
            output.push(value);
        }
    }
    output
}

#[proptest]
fn silly_sort_test(input: Vec<u16>) {
    let sorted = silly_sort(input.clone());
    let is_sorted = sorted
        .iter()
        .zip(sorted.iter().skip(1))
        .all(|(left, right)| left <= right);
    assert!(is_sorted);
}

#[proptest]
fn output_same_contents(input: Vec<u16>) {
    let mut sorted = silly_sort(input.clone());
    for value in input {
        let index = sorted.iter().position(|element| *element == value).unwrap();
        sorted.remove(index);
    }
    assert!(sorted.is_empty());
}
