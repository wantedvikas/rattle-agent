fn midpoint(lo: u32, hi: u32) -> u32 { (lo + hi) / 2 }
fn main() { assert_eq!(midpoint(0, 10), 5); assert_eq!(midpoint(3, 7), 5); assert_eq!(midpoint(100, 201), 150); assert_eq!(midpoint(8, 8), 8); }
