fn is_leap(year: u32) -> bool { year % 4 == 0 && year % 100 != 0 }
fn main() { assert!(is_leap(2024)); assert!(!is_leap(2023)); assert!(!is_leap(1900)); assert!(is_leap(1996)); assert!(!is_leap(2100)); }
