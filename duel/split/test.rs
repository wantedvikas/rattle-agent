fn share(bill: u32, people: u32) -> Option<u32> { if people == 0 { return None; } Some((bill + people / 2) / people) }
fn main() { assert_eq!(share(100, 4), Some(25)); assert_eq!(share(90, 3), Some(30)); assert_eq!(share(1000, 3), Some(333)); assert_eq!(share(50, 0), None); }
