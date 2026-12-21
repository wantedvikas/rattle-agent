fn search(items: &[u32], key: u32) -> Option<usize> { if items.len() == 0 { return None; } let mut lo = 0; let mut hi = items.len() - 1;
  while lo <= hi { let mid = lo + (hi - lo) / 2; if items[mid] == key { return Some(mid); } if items[mid] < key { lo = mid + 1; } else { hi = mid - 1; } } None }
fn main() { let a = [1, 3, 5, 7, 9]; assert_eq!(search(&a, 5), Some(2)); assert_eq!(search(&a, 1), Some(0)); assert_eq!(search(&a, 9), Some(4)); assert_eq!(search(&a, 4), None); assert_eq!(search(&a, 10), None); assert_eq!(search(&[], 3), None); }
