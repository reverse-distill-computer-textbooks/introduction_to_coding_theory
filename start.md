# Start here

These notes follow the eleven chapters of van Lint’s [1982 first edition](https://link.springer.com/book/10.1007/978-3-662-07998-0), from the algebra primer through convolutional codes. Numbered Comments and Problems have their own study blocks; practice questions are written for this guide.

![From a fault model through redundancy to a check](diagrams/compare.svg)

## Choose the model before the code

- **Bit flips within transmitted words:** start with [linear block codes](chapters/03.md). Ask whether a syndrome must detect a bad word, locate a bounded number of flips, or support probabilistic decoding when several words look plausible.
- **A resource limit or target distance:** use the [bounds chapter](chapters/05.md) before choosing an encoder. Separate a constructive lower bound from a proof that no bigger code can exist.
- **Faults during integer calculation:** read [arithmetic codes](chapters/10.md). This is redundancy that can survive certain arithmetic operations, not entropy compression.
- **A stream with memory and known framing:** read [convolutional codes](chapters/11.md). The decoder must track paths, not just make independent decisions on each output pair.

One subtle distinction: a theorem about a minimum distance is not automatically a guarantee for a particular algorithm or a known error distribution. Restate the error model before comparing a benchmark with a bound.

## AN arithmetic lab

[Python](examples/python/an_code.py) · [Rust](examples/rust/an_code.rs) · [Python tests](tests/test_an_code.py)

The encoded value `7n` lets an unsigned 8-bit adder operate on encoded operands as long as overflow is rejected. Payload range is 0–36; a single bit flip changes the stored integer by ±2^i, never divisible by 7. All 1,369 operand pairs and 296 single-bit corruptions are checked in both ports. The two-bit mask `00100100` turns 49 into 21, a valid but incorrect word. These are checks on a precisely defined fault model, not end-to-end arithmetic certification. The fact that a particular wrapped sum fails the residue test does not mean arbitrary machine overflow is an acceptable control flow.

## Viterbi trellis lab

[Python](examples/python/trellis.py) · [Rust](examples/rust/trellis.rs) · [Python tests](tests/test_trellis.py)

The (7,5) octal generator emits two bits for each bit entering a two-memory-element shift register. Zero initial state and two appended zero inputs make the final state known. Viterbi keeps only the least-cost prefix reaching each state: prefixes meeting at a state have the same possible futures. The model uses equally weighted missing matches (Hamming cost) and explicit lexicographic tie-breaking; use calibrated soft costs for soft observations instead. For clarity the lab stores whole prefixes rather than doing traceback through a fixed buffer.

An independent reference enumerates every candidate input and minimizes distance directly for each of 5,456 received frames of two to six symbols; agreement includes tie resolution. A zero-cost path means exact agreement with a legal encoded frame, not proof of which data a noisy channel originally sent.

## Make the mistake visible

Try adding a decoder that ignores final state. Compare the two outputs on every received frame. A cheaper path may win in the unconstrained model solely because it violates the actual framing rule. Then compare this with sending the wrong overflow convention to the AN checker: both bugs are model mismatches, not arithmetic defects.
