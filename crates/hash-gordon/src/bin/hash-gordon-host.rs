#![doc = include_str!("../../README.md")]
#![forbid(unsafe_code)]

fn main() -> std::io::Result<()> {
    let program = std::env::current_exe()?;
    let outside = hash_gordon::Outside::system(&program);
    let (mut input, mut output) = (std::io::stdin().lock(), std::io::stdout().lock());
    hash_gordon::converse(&mut input, &mut output, &outside)
}
