"""AN arithmetic check for non-wrapping unsigned 8-bit encoded values."""
A = 7
LIMIT = 255


def encode(value):
    if not 0 <= value <= LIMIT // A:
        raise ValueError("payload out of range")
    return A * value


def decode(value):
    if not 0 <= value <= LIMIT or value % A:
        return None
    return value // A


def coded_add(left, right):
    if decode(left) is None or decode(right) is None or left + right > LIMIT:
        return None
    return left + right


if __name__ == "__main__":
    print("13 + 22 =", decode(coded_add(encode(13), encode(22))))
    print("Wrapped encoded result accepted:", str(decode((encode(30) + encode(20)) & LIMIT) is not None).lower())
    good = encode(7)
    changed = good ^ 0b00100100
    print("Some multibit errors are missed:", str(decode(changed) is not None and good != changed).lower())
