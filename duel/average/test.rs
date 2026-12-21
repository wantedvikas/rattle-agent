fn average(items: &[u32]) -> Option<u32> { if items.len() == 0 { return None; } let mut sum: u32 = 0; for &x in items { sum += x; } Some(sum / items.len() as u32) }
fn main() { assert_eq!(average(&[2, 4, 6]), Some(4)); assert_eq!(average(&[]), None); assert_eq!(average(&[70, 80, 90, 100]), Some(85)); assert_eq!(average(&[7]), Some(7)); }
