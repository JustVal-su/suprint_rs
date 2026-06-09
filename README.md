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

### The suprint function

Use the suprint function if you just want to print text without any additional styles.

```rust
suprint(format!("{}", your_text)); // works with the the following types : &str, String, &String,Box<str>, Cow<'_, str> or any personalized type implementing AsRef<str>.

// if your_text's type is &str, just use
suprint(your_text)
```

#### Example with Lorem Ipsum

![output example](https://raw.githubusercontent.com/JustVal-su/suprint_rs/refs/heads/main/output.jpg)

### The suprint_return function

If you want your text to be printed with a specific style (for example, coloring it in rgb(183, 65, 14)), you can use the suprint_return function that will return a `Vec<String>` enabling you to modify the strings' style when you will print them.

```rust
    let lines = suprint_return(your_text); // return a Vec<String>
    for i in 0..lines.len() { // rendering the colored text line by line
        let usize_i: usize = i as usize;
        println!("{}", lines[usize_i].truecolor(183, 65, 14)); // here the "colored" library is used. Install it with 'cargo add colored' and import it with 'use colored::Colorize;'
    }
```

#### Example with Lorem Ipsum

![colored output example](https://raw.githubusercontent.com/JustVal-su/suprint_rs/refs/heads/main/colored_input.jpg)