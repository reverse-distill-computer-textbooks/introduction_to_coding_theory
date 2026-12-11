// AN arithmetic check for non-wrapping unsigned 8-bit encoded values.
const A: u8 = 7;

fn encode(value: u8) -> Option<u8> {
    value.checked_mul(A)
}
fn decode(value: u8) -> Option<u8> {
    (value % A == 0).then_some(value / A)
}
fn coded_add(left: u8, right: u8) -> Option<u8> {
    decode(left)?;
    decode(right)?;
    left.checked_add(right)
}
fn main() {
    let code = |x| encode(x).unwrap();
    println!("13 + 22 = {}", decode(coded_add(code(13), code(22)).unwrap()).unwrap());
    println!("Wrapped encoded result accepted: {}", decode(code(30).wrapping_add(code(20))).is_some());
    let good = code(7);
    let changed = good ^ 0b00100100;
    println!("Some multibit errors are missed: {}", decode(changed).is_some() && good != changed);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_pairs_and_single_bit_errors() {
        for x in 0..=36 { for y in 0..=36 {
            let result = coded_add(encode(x).unwrap(),encode(y).unwrap());
            assert_eq!(result.and_then(decode), (x + y <= 36).then_some(x + y));
        }}
        for x in 0..=36 { for i in 0..8 {
            assert_eq!(decode(encode(x).unwrap() ^ (1 << i)),None);
        }}
        assert!(encode(37).is_none());
        assert!(coded_add(1, 7).is_none());
    }
    #[test]
    fn confirm_counterexamples() {
        assert_eq!(decode(0b00110001 ^ 0b00100100), Some(3));
        assert_eq!(decode(encode(30).unwrap().wrapping_add(encode(20).unwrap())), None);
    }
}
