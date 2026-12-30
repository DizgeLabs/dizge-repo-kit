use std::io::{self, Write};

fn main() -> io::Result<()> {
    writeln!(io::stdout(), "{}", greeting::greet("world"))
}
