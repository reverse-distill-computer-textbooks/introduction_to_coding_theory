// Hard-decision Viterbi for a rate-1/2 memory-two code (7,5) octal.
fn encode(bits: &[u8]) -> Result<Vec<u8>, &'static str> {
    if bits.iter().any(|&x| x > 1) { return Err("expected bits"); }
    let (mut p, mut q) = (0, 0);
    let mut out = Vec::new();
    for u in bits.iter().copied().chain([0, 0]) {
        out.push(2 * (u ^ p ^ q) + (u ^ q));
        (p, q) = (u, p);
    }
    Ok(out)
}

fn decode(symbols: &[u8]) -> Result<(usize, Vec<u8>), &'static str> {
    if symbols.len() < 2 || symbols.iter().any(|&x| x > 3) {
        return Err("expected a terminated sequence of two-bit symbols");
    }
    let mut paths: [Option<(usize, Vec<u8>)>; 4] = [Some((0, vec![])), None, None, None];
    for &y in symbols {
        let mut successors: [Option<(usize, Vec<u8>)>; 4] = [None, None, None, None];
        for (state, path) in paths.iter().enumerate() {
            if let Some((cost, bits)) = path {
                for u in 0u8..=1 {
                    let reg = (u << 2) | state as u8;
                    let sym = 2 * ((reg & 7).count_ones() % 2) as u8 + ((reg & 5).count_ones() % 2) as u8;
                    let mut extended = bits.clone();
                    extended.push(u);
                    let next = (cost + (sym ^ y).count_ones() as usize, extended);
                    let slot = &mut successors[(reg >> 1) as usize];
                    if slot.as_ref().is_none_or(|best| &next < best) { *slot = Some(next); }
                }
            }
        }
        paths = successors;
    }
    let (cost, mut out) = paths[0].take().unwrap();
    out.truncate(out.len() - 2);
    Ok((cost, out))
}

fn main() {
    let mut frame = encode(&[1, 0, 1, 1]).unwrap();
    frame[1] ^= 1;
    let (cost, bits) = decode(&frame).unwrap();
    println!("symbols: {frame:?}");
    println!("cost: {cost}; decoded: {bits:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_short_received_word() {
        let mut checked = 0;
        for steps in 2..=6 {
            let code: Vec<_> = (0..1usize << (steps-2)).map(|n| {
                let bits: Vec<_> = (0..(steps-2)).rev().map(|i| ((n >> i) & 1) as u8).collect();
                (encode(&bits).unwrap(), bits)
            }).collect();
            for n in 0..1usize << (2*steps) {
                let y: Vec<_> = (0..steps).map(|i| ((n >> (2*i)) & 3) as u8).collect();
                let best = code.iter().map(|(word,bits)| (word.iter().zip(&y)
                    .map(|(a,b)| (a ^ b).count_ones() as usize).sum(), bits)).min().unwrap();
                assert_eq!(decode(&y), Ok((best.0, best.1.clone())));
                checked += 1;
            }
        }
        assert_eq!(checked, 5456);
    }
    #[test]
    fn reject_malformed_input() {
        assert!(encode(&[2]).is_err());
        assert!(decode(&[0]).is_err());
        assert!(decode(&[0,4]).is_err());
    }
}
