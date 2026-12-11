"""Hard-decision Viterbi for a rate-1/2 memory-two code (7,5) octal."""

def encode(bits):
    if any(u not in (0, 1) for u in bits):
        raise ValueError("expected bits")
    p, q = 0, 0
    out = []
    for u in [*bits, 0, 0]:
        out.append(2 * (u ^ p ^ q) + (u ^ q))
        p, q = u, p
    return out


def decode(symbols):
    """Return (Hamming cost, lexicographically first optimal information bits)."""
    if len(symbols) < 2 or any(y not in range(4) for y in symbols):
        raise ValueError("expected a terminated sequence of two-bit symbols")
    paths = {0: (0, ())}
    for y in symbols:
        successors = {}
        for state, (cost, bits) in paths.items():
            for u in (0, 1):
                reg = (u << 2) | state
                symbol = 2 * ((reg & 7).bit_count() % 2) + ((reg & 5).bit_count() % 2)
                s = reg >> 1
                candidate = (cost + (symbol ^ y).bit_count(), (*bits, u))
                if s not in successors or candidate < successors[s]:
                    successors[s] = candidate
        paths = successors
    cost, bits = paths[0]
    return cost, list(bits[:-2])


if __name__ == "__main__":
    frame = encode([1, 0, 1, 1])
    frame[1] ^= 1
    cost, bits = decode(frame)
    print(f"symbols: {frame}")
    print(f"cost: {cost}; decoded: {bits}")
