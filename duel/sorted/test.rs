fn is_sorted(items: &[u32]) -> bool { let mut i = 0; while i < items.len() - 1 { if items[i] > items[i + 1] { return false; } i += 1; } true }
fn main() { assert!(is_sorted(&[1, 2, 3])); assert!(!is_sorted(&[3, 1, 2])); assert!(is_sorted(&[5])); assert!(is_sorted(&[2, 2, 9])); }
