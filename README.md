# suprint_rs
A simple rust library to display text on multiple lines without cutting words.

## Installation

Install it via crates.io
```bash
cargo add suprint_rs
```

## Importation

```rust
use suprint_rs::suprint;
```

## Usage

```rust
suprint(format!("{}", your_text)); // works with the the following types : &str, String, &String,Box<str>, Cow<'_, str> or any personalized type implementing AsRef<str>.

// if your_text's type is &str, just use
suprint(your_text)
```

## Output

Example with Lorem Ipsum

![output example](./output.jpg)
