# nrc1

First simple crate made by student.  
Contains a library with basic functions: `add`, `max`, and an example of usage in a binary file.

---

## How to launch

```bash
cargo run
```

You can also pass two numbers as arguments:

```bash
cargo run -- 2 3
```

---

## Usage Example

```rust
use nrc1::{add, max};

fn main() {
    println!("2 + 3 = {}", add(2, 3));
    println!("max(5, 10) = {}", max(5, 10));
}
```

---

## Testing

```bash
cargo test
```

---

## License

MIT OR Apache-2.0
