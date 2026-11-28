# instruction-decoding

An x86 instruction decoder in Rust, built while working through the
[Performance-Aware Programming](https://www.computerenhance.com/p/table-of-contents)
series by Casey Muratori. It reads a flat binary of 16-bit machine code and
prints each instruction it recognises, falling back to a raw `db` dump for the
rest.

```sh
nasm -f bin -o listing_0038 asm/listing_0038_many_register_mov.asm
cargo run -- listing_0038
```

```
Decoding `listing_0038` into machine instructions.
mov cx, bx
mov ch, ah
...
```

## Layout

- `args` — clap argument parsing
- `reader` — streams the file in 2-byte chunks into a callback
- `decoder` — parses the pair into an `Instruction` and prints it

## Encoding

Only register-to-register `mov` is recognised (opcode `100010` in bits 7..2 of
byte 0, `D` and `W` flags in bits 1 and 0, REG/R_M 3-bit codes in byte 1). `W`
picks byte (`al`…`bh`) or word (`ax`…`di`) registers; `D` picks the destination.

The MOD bits are ignored and instructions are always read as 2 bytes, so memory
operands and immediates are misdecoded or missed. `asm/` holds the homework
listings from [cmuratori/computer_enhance](https://github.com/cmuratori/computer_enhance)
and is gitignored — assemble your own binaries to decode.

```sh
cargo test
```
