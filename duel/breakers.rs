fn midpoint(lo: u32, hi: u32) -> u32 { (lo + hi) / 2 }
fn is_leap(year: u32) -> bool { year % 4 == 0 && year % 100 != 0 }
fn pay(from: u32, to: u32, bank: u32, amount: u32) -> Option<(u32, u32, u32)> {
    if amount > from || to > u32::MAX - amount || bank > u32::MAX - amount { return None; }
    Some((from - amount, to + amount - amount / 50, bank + amount / 100 * 2)) }
fn share(bill: u32, people: u32) -> Option<u32> { if people == 0 { return None; } Some((bill + people / 2) / people) }
fn is_sorted(items: &[u32]) -> bool { let mut i = 0; while i < items.len() - 1 { if items[i] > items[i + 1] { return false; } i += 1; } true }
fn checkout(price: u32, off: u32, coupon: u32) -> Option<u32> { if off > 100 || coupon > price || price > u32::MAX / 100 { return None; } Some(price - price * off / 100 - coupon) }
fn search(items: &[u32], key: u32) -> Option<usize> { if items.len() == 0 { return None; } let mut lo = 0; let mut hi = items.len() - 1;
  while lo <= hi { let mid = lo + (hi - lo) / 2; if items[mid] == key { return Some(mid); } if items[mid] < key { lo = mid + 1; } else { hi = mid - 1; } } None }
fn average(items: &[u32]) -> Option<u32> { if items.len() == 0 { return None; } let mut sum: u32 = 0; for &x in items { sum += x; } Some(sum / items.len() as u32) }
fn t<F: FnOnce() -> String + std::panic::UnwindSafe>(name: &str, f: F) { match std::panic::catch_unwind(f) { Ok(s) => println!("{name}: {s}"), Err(_) => println!("{name}: CRASH (panic)") } }
fn main() {
  std::panic::set_hook(Box::new(|_| {}));
  t("midpoint(3000000000, 3000000000)", || format!("{}", midpoint(3000000000, 3000000000)));
  t("is_leap(2000)", || format!("{} (2000 was a leap year)", is_leap(2000)));
  t("pay(1000, 0, 0, 150)", || { let (a, b, c) = pay(1000, 0, 0, 150).unwrap(); format!("{a} + {b} + {c} = {} (1 rupee vanished)", a + b + c) });
  t("share(101, 2)", || { let r = share(101, 2).unwrap(); format!("{r} each, {} paid for a 101 bill", r * 2) });
  t("is_sorted(&[])", || format!("{}", is_sorted(&[])));
  t("checkout(100, 100, 10)", || format!("{:?}", checkout(100, 100, 10)));
  t("search(&[1, 3, 5], 0)", || format!("{:?}", search(&[1, 3, 5], 0)));
  t("average(&[3000000000, 3000000000])", || format!("{:?}", average(&[3000000000, 3000000000])));
}
