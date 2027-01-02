#[doc = include_str!("../docs/api/desktop_entry.md")]
#[must_use]
pub fn desktop_entry(command: &[String]) -> Option<String> {
    let exec = exec_value(command)?;
    let lines = ["[Desktop Entry]", "Type=Application", "Name=Hash Gordon", "Icon=hash-gordon"];
    Some(format!("{}\nTerminal=false\nExec={exec}\n", lines.join("\n")))
}

#[doc = include_str!("../docs/api/exec_value.md")]
#[must_use]
pub fn exec_value(command: &[String]) -> Option<String> {
    quoted(command, &['"', '\\', '$', '`', '%'])
}

#[doc = include_str!("../docs/api/run_value.md")]
#[must_use]
pub fn run_value(command: &[String]) -> Option<String> {
    let open = command.iter().all(|word| !word.ends_with('\\'));
    open.then(|| quoted(command, &['"']))?
}

fn quoted(command: &[String], refused: &[char]) -> Option<String> {
    let unsafe_one = |one: char| one.is_control() || refused.contains(&one);
    let plain = command.iter().all(|word| !word.chars().any(unsafe_one));
    let words = command.iter().map(|word| ["\"", word, "\""].concat());
    plain.then(|| words.collect::<Vec<_>>().join(" "))
}
