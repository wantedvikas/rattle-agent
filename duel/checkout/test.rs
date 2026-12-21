fn checkout(price: u32, off: u32, coupon: u32) -> Option<u32> { if off > 100 || coupon > price || price > u32::MAX / 100 { return None; } Some(price - price * off / 100 - coupon) }
fn main() { assert_eq!(checkout(1000, 10, 50), Some(850)); assert_eq!(checkout(500, 0, 100), Some(400)); assert_eq!(checkout(999, 20, 0), Some(800)); assert_eq!(checkout(100, 10, 200), None); }
