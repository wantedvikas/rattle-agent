fn pay(from: u32, to: u32, bank: u32, amount: u32) -> Option<(u32, u32, u32)> {
    if amount > from || to > u32::MAX - amount || bank > u32::MAX - amount { return None; }
    let to_receiver = amount - amount / 50; let to_bank = amount / 100 * 2;
    Some((from - amount, to + to_receiver, bank + to_bank)) }
fn main() { assert_eq!(pay(5000, 0, 0, 1000), Some((4000, 980, 20))); assert_eq!(pay(5000, 100, 0, 500), Some((4500, 590, 10))); assert_eq!(pay(100, 0, 0, 200), None);
  for a in [100, 200, 1000, 2500, 10000] { let (x, y, z) = pay(20000, 0, 0, a).unwrap(); assert_eq!(x + y + z, 20000); } }
