//! `rig skill [topic] [--list]`: prints the skills compiled into `rig`. Needs no workspace,
//! so an agent can read it before `rig init`.

use std::io;

use crate::skills;

/// Prints the entry skill, one skill, or the list of skills.
pub fn run(topic: Option<&str>, list: bool) -> io::Result<()> {
    if list {
        let all = skills::all();
        let width = all.iter().map(|s| s.name.len()).max().unwrap_or(0);
        for skill in all {
            println!("{:<width$}  {}", skill.name, skill.description.trim());
        }
        return Ok(());
    }
    let skill = match topic {
        Some(topic) => skills::find(topic)?,
        None => skills::entry(),
    };
    print!("{}", skill.body);
    if !skill.body.ends_with('\n') {
        println!();
    }
    Ok(())
}
