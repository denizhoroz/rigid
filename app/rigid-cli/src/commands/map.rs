//! `rig map` (alias `rig roadmap`): reads and changes `ROADMAP.md`. Each change rewrites only
//! the lines it touches, so text written by hand stays.

use std::fs;
use std::io::{self, Write};
use std::ops::Range;
use std::path::Path;

use crate::cli::{FeatureCommand, MapCommand, MilestoneCommand, PhaseCommand};
use crate::templater::{self, Feature, Phase};
use crate::workspace::{self, invalid};

/// Runs `rig map`: prints the overview, or applies one change and saves the file.
pub fn run(command: Option<MapCommand>) -> io::Result<()> {
    let path = workspace::find()?.join("ROADMAP.md");
    let mut map = Map::read(&path)?;
    let Some(command) = command else {
        return io::stdout().write_all(map.overview().as_bytes());
    };
    let message = map.apply(command)?;
    let reached = map.tick_milestones();
    let mut text = map.lines.join(map.newline);
    text.push_str(map.newline);
    fs::write(&path, text)?;
    super::say(format_args!("{message}"))?;
    for name in reached {
        super::say(format_args!("Milestone reached: {name}"))?;
    }
    Ok(())
}

/// `ROADMAP.md` as lines, without line endings.
struct Map {
    lines: Vec<String>,
    /// The line ending to write back: a CRLF file stays CRLF.
    newline: &'static str,
}

/// A `## Phase N: name` or `#### Feature N.M: name` heading.
struct Heading {
    number: (usize, usize),
    line: usize,
    name: String,
}

/// Fails unless `ROADMAP.md` in `project` has Feature `number`.
pub fn check_feature(project: &Path, number: (usize, usize)) -> io::Result<()> {
    Map::read(&project.join("ROADMAP.md"))?
        .feature(number)
        .map(|_| ())
}

impl Map {
    fn read(path: &Path) -> io::Result<Map> {
        let text = workspace::read(path)?;
        Ok(Map {
            lines: lines_of(&text),
            newline: if text.contains("\r\n") { "\r\n" } else { "\n" },
        })
    }

    fn apply(&mut self, command: MapCommand) -> io::Result<String> {
        match command {
            MapCommand::Current { phase } => {
                self.phase(phase)?;
                let text = format!("**Current Phase:** Phase {phase}");
                match self.find_line(0..self.lines.len(), "**Current Phase:**") {
                    Ok(line) => self.lines[line] = text,
                    // A new roadmap has none yet: it goes at the end of `# Status`.
                    Err(_) => {
                        let status = self.find_line(0..self.lines.len(), "# Status")?;
                        self.insert_block(self.next_heading(status, 1), &text);
                    }
                }
                Ok(format!("Current Phase: Phase {phase}"))
            }
            MapCommand::Milestone {
                command: MilestoneCommand::Add { name },
            } => {
                // Trimmed, as names are when read back, so " MVP" cannot duplicate "MVP".
                let name = one_line(&name, "milestone name")?;
                if name.eq_ignore_ascii_case("None") {
                    return Err(invalid(
                        "`None` means no milestone in ROADMAP.md; pick another name",
                    ));
                }
                let milestones = self.milestones();
                if milestones.iter().any(|(_, _, m)| m == name) {
                    return Err(invalid(format!("milestone {name:?} already exists")));
                }
                let item = templater::milestone(name)?;
                if let Some(&(line, _, _)) = milestones.last() {
                    self.lines.splice(line + 1..line + 1, lines_of(&item));
                } else if let Ok(heading) = self.milestones_heading() {
                    let mut new = lines_of(&item);
                    new.insert(0, String::new());
                    self.lines.splice(heading + 1..heading + 1, new);
                } else {
                    // A new roadmap has no `## Milestones` yet: it goes first under `# Phases`.
                    let end = self.next_heading(self.phases_heading()?, 6);
                    self.insert_block(end, &format!("## Milestones\n\n{item}"));
                }
                Ok(format!("Added milestone {name}"))
            }
            MapCommand::Phase {
                command:
                    PhaseCommand::Add {
                        name,
                        description,
                        goal,
                        depends,
                        end_milestones,
                    },
            } => {
                let name = one_line(&name, "name")?;
                let number = self.phases().iter().map(|p| p.number.0).max().unwrap_or(0) + 1;
                let depends = self.phase_ref(depends)?;
                let end_milestones = self.milestone_list(&end_milestones)?;
                let text = templater::phase(Phase {
                    number,
                    name,
                    description: one_line_or_empty(description.as_deref(), "description")?,
                    goal: one_line_or_empty(goal.as_deref(), "goal")?,
                    depends: &depends,
                    end_milestones: &end_milestones,
                })?;
                let phases_end = self.next_heading(self.phases_heading()?, 1);
                self.insert_block(phases_end, &text);
                Ok(format!("Added Phase {number}: {name}"))
            }
            MapCommand::Phase {
                command:
                    PhaseCommand::Set {
                        number,
                        name,
                        description,
                        goal,
                        status,
                        depends,
                        end_milestones,
                    },
            } => {
                if name.is_none()
                    && description.is_none()
                    && goal.is_none()
                    && status.is_none()
                    && depends.is_none()
                    && end_milestones.is_empty()
                {
                    return Err(invalid("nothing to change: give at least one --flag"));
                }
                let what = format!("Phase {number}");
                let line = self.phase(number)?.line;
                if let Some(depends) = depends {
                    check_no_loop(
                        number,
                        depends,
                        |n| self.phase_depends(n),
                        |n| format!("Phase {n}"),
                        self.phases().len(),
                    )?;
                }
                // A phase's own fields end at its first sub-heading (`### Features`).
                let own = line..self.next_heading(line, 6);
                if !end_milestones.is_empty() {
                    let value = self.milestone_list(&end_milestones)?;
                    self.set_field(own.clone(), "End milestones", &value, &what)?;
                }
                if depends.is_some() {
                    let value = self.phase_ref(depends)?;
                    self.set_field(own.clone(), "Depends on", &value, &what)?;
                }
                if let Some(status) = status {
                    self.set_field(own.clone(), "Status", status.text(), &what)?;
                }
                if let Some(goal) = &goal {
                    self.set_field(own.clone(), "Goal", one_line(goal, "goal")?, &what)?;
                }
                if let Some(description) = &description {
                    self.set_description(own, one_line(description, "description")?, &what)?;
                }
                if let Some(name) = &name {
                    self.lines[line] = format!("## Phase {number}: {}", one_line(name, "name")?);
                }
                Ok(format!("Updated {what}"))
            }
            MapCommand::Feature {
                command:
                    FeatureCommand::Add {
                        phase,
                        name,
                        description,
                        depends,
                        milestone,
                    },
            } => {
                let name = one_line(&name, "name")?;
                let phase_line = self.phase(phase)?.line;
                let number = self
                    .features()
                    .iter()
                    .filter(|f| f.number.0 == phase)
                    .map(|f| f.number.1)
                    .max()
                    .unwrap_or(0)
                    + 1;
                let depends = self.feature_ref(depends)?;
                let milestone = self.milestone_list(milestone.as_slice())?;
                let text = templater::feature(Feature {
                    phase,
                    number,
                    name,
                    description: one_line_or_empty(description.as_deref(), "description")?,
                    depends: &depends,
                    milestone: &milestone,
                })?;
                let phase_end = self.next_heading(phase_line, 2);
                self.insert_block(phase_end, &text);
                Ok(format!("Added Feature {phase}.{number}: {name}"))
            }
            MapCommand::Feature {
                command:
                    FeatureCommand::Set {
                        number,
                        name,
                        description,
                        status,
                        depends,
                        milestone,
                    },
            } => {
                if name.is_none()
                    && description.is_none()
                    && status.is_none()
                    && depends.is_none()
                    && milestone.is_none()
                {
                    return Err(invalid("nothing to change: give at least one --flag"));
                }
                let (phase, feature) = number;
                let what = format!("Feature {phase}.{feature}");
                let line = self.feature(number)?.line;
                if let Some(depends) = depends {
                    check_no_loop(
                        number,
                        depends,
                        |n| self.feature_depends(n),
                        |(p, f)| format!("Feature {p}.{f}"),
                        self.features().len(),
                    )?;
                }
                let block = line..self.next_heading(line, 4);
                if let Some(milestone) = &milestone {
                    let value = self.milestone_list(std::slice::from_ref(milestone))?;
                    self.set_field(block.clone(), "Milestone", &value, &what)?;
                }
                if depends.is_some() {
                    let value = self.feature_ref(depends)?;
                    self.set_field(block.clone(), "Depends on", &value, &what)?;
                }
                if let Some(status) = status {
                    self.set_field(block.clone(), "Status", status.text(), &what)?;
                }
                if let Some(description) = &description {
                    self.set_description(block, one_line(description, "description")?, &what)?;
                }
                if let Some(name) = &name {
                    self.lines[line] = format!(
                        "#### Feature {phase}.{feature}: {}",
                        one_line(name, "name")?
                    );
                }
                Ok(format!("Updated {what}"))
            }
        }
    }

    /// Current phase, milestones, then each phase with its features and status.
    fn overview(&self) -> String {
        if self.milestones().is_empty() && self.phases().is_empty() {
            return "Map empty.\n".into();
        }
        let mut out = String::new();
        if let Ok(line) = self.find_line(0..self.lines.len(), "**Current Phase:**") {
            out += &format!("{}\n", self.lines[line].replace("**", ""));
        }
        let milestones = self.milestones();
        if !milestones.is_empty() {
            out += "Milestones:\n";
        }
        for (_, ticked, name) in milestones {
            out += &format!("  [{}] {name}\n", if ticked { "x" } else { " " });
        }
        let features = self.features();
        for phase in self.phases() {
            let own = phase.line..self.next_heading(phase.line, 6);
            out += &format!(
                "Phase {}: {} ({})\n",
                phase.number.0,
                phase.name,
                self.field(own, "Status").unwrap_or("?")
            );
            for feature in features.iter().filter(|f| f.number.0 == phase.number.0) {
                let block = feature.line..self.next_heading(feature.line, 4);
                out += &format!(
                    "  {}.{} {} ({})\n",
                    feature.number.0,
                    feature.number.1,
                    feature.name,
                    self.field(block, "Status").unwrap_or("?")
                );
            }
        }
        out
    }

    /// Ticks each milestone whose features are all Completed and unticks the rest. A milestone
    /// with no features is left alone. Returns the milestones that were just reached.
    fn tick_milestones(&mut self) -> Vec<String> {
        let features: Vec<(String, bool)> = self
            .features()
            .iter()
            .filter_map(|f| {
                let block = f.line..self.next_heading(f.line, 4);
                let milestone = self.field(block.clone(), "Milestone")?.to_string();
                Some((milestone, self.field(block, "Status") == Some("Completed")))
            })
            .collect();
        let mut reached = Vec::new();
        for (line, ticked, name) in self.milestones() {
            let done: Vec<bool> = features
                .iter()
                .filter(|(m, _)| *m == name)
                .map(|&(_, done)| done)
                .collect();
            if done.is_empty() {
                continue;
            }
            let now = done.iter().all(|&d| d);
            if now != ticked {
                self.lines[line] = format!("- [{}] {name}", if now { "x" } else { " " });
                if now {
                    reached.push(name);
                }
            }
        }
        reached
    }

    fn phases(&self) -> Vec<Heading> {
        self.headings("## Phase ", |n| n.parse().ok().map(|n| (n, 0)))
    }

    fn features(&self) -> Vec<Heading> {
        self.headings("#### Feature ", |n| crate::cli::feature_number(n).ok())
    }

    /// Every heading `<prefix><number>: <name>` whose number `parse` accepts.
    fn headings(
        &self,
        prefix: &str,
        parse: impl Fn(&str) -> Option<(usize, usize)>,
    ) -> Vec<Heading> {
        self.lines
            .iter()
            .enumerate()
            .filter_map(|(line, text)| {
                let (number, name) = text.strip_prefix(prefix)?.split_once(':')?;
                Some(Heading {
                    number: parse(number.trim())?,
                    line,
                    name: name.trim().to_string(),
                })
            })
            .collect()
    }

    fn phase(&self, number: usize) -> io::Result<Heading> {
        self.phases()
            .into_iter()
            .find(|p| p.number.0 == number)
            .ok_or_else(|| invalid(format!("ROADMAP.md has no Phase {number}")))
    }

    fn feature(&self, number: (usize, usize)) -> io::Result<Heading> {
        self.features()
            .into_iter()
            .find(|f| f.number == number)
            .ok_or_else(|| {
                invalid(format!(
                    "ROADMAP.md has no Feature {}.{}",
                    number.0, number.1
                ))
            })
    }

    /// `Phase N` for `--depends N`, after checking the phase exists; empty for none.
    fn phase_ref(&self, depends: Option<usize>) -> io::Result<String> {
        depends.map_or(Ok(String::new()), |n| {
            self.phase(n).map(|_| format!("Phase {n}"))
        })
    }

    /// `Feature N.M` for `--depends N.M`, after checking the feature exists; empty for none.
    fn feature_ref(&self, depends: Option<(usize, usize)>) -> io::Result<String> {
        depends.map_or(Ok(String::new()), |n| {
            self.feature(n).map(|_| format!("Feature {}.{}", n.0, n.1))
        })
    }

    /// The names, trimmed and joined with `, `, after checking each milestone exists; empty
    /// for none.
    fn milestone_list(&self, names: &[String]) -> io::Result<String> {
        let known = self.milestones();
        let mut list = Vec::new();
        for name in names {
            let name = name.trim();
            if !known.iter().any(|(_, _, m)| m == name) {
                return Err(invalid(if name.eq_ignore_ascii_case("None") {
                    "`None` means no milestone: leave the flag out, or clear the line in \
                     ROADMAP.md by hand"
                        .into()
                } else {
                    format!("no milestone named {name:?}; add it with `rig map milestone add`")
                }));
            }
            if !list.contains(&name) {
                list.push(name);
            }
        }
        Ok(list.join(", "))
    }

    /// The phase that phase `number` waits for, read from its `**Depends on:**` line.
    fn phase_depends(&self, number: usize) -> Option<usize> {
        let phase = self.phase(number).ok()?;
        let own = phase.line..self.next_heading(phase.line, 6);
        let value = self.field(own, "Depends on")?;
        value.strip_prefix("Phase ")?.trim().parse().ok()
    }

    /// The feature that feature `number` waits for, read from its `**Depends on:**` line.
    fn feature_depends(&self, number: (usize, usize)) -> Option<(usize, usize)> {
        let feature = self.feature(number).ok()?;
        let block = feature.line..self.next_heading(feature.line, 4);
        let value = self.field(block, "Depends on")?;
        crate::cli::feature_number(value.strip_prefix("Feature ")?.trim()).ok()
    }

    fn phases_heading(&self) -> io::Result<usize> {
        self.find_line(0..self.lines.len(), "# Phases")
    }

    fn milestones_heading(&self) -> io::Result<usize> {
        self.find_line(0..self.lines.len(), "## Milestones")
    }

    /// (line, ticked, name) of each `- [ ] name` item under `## Milestones`; none if the
    /// heading is not there yet.
    fn milestones(&self) -> Vec<(usize, bool, String)> {
        let Ok(start) = self.milestones_heading() else {
            return Vec::new();
        };
        let end = self.next_heading(start, 6);
        (start + 1..end)
            .filter_map(|line| {
                let text = &self.lines[line];
                let (ticked, name) = if let Some(name) = text.strip_prefix("- [ ]") {
                    (false, name)
                } else {
                    (
                        true,
                        text.strip_prefix("- [x]").or(text.strip_prefix("- [X]"))?,
                    )
                };
                Some((line, ticked, name.trim().to_string()))
            })
            .collect()
    }

    /// The line after `from` that starts a heading of level `max_level` or higher (fewer `#`),
    /// or the end of the file.
    fn next_heading(&self, from: usize, max_level: usize) -> usize {
        (from + 1..self.lines.len())
            .find(|&line| {
                let text = &self.lines[line];
                let level = text.chars().take_while(|&c| c == '#').count();
                (1..=max_level).contains(&level) && text[level..].starts_with(' ')
            })
            .unwrap_or(self.lines.len())
    }

    /// The first line in `range` that starts with `start`.
    fn find_line(&self, range: Range<usize>, start: &str) -> io::Result<usize> {
        range
            .clone()
            .find(|&line| self.lines[line].starts_with(start))
            .ok_or_else(|| invalid(format!("ROADMAP.md has no line starting with {start:?}")))
    }

    /// The value of the `**<name>:** value` line in `range`.
    fn field(&self, range: Range<usize>, name: &str) -> Option<&str> {
        let start = format!("**{name}:**");
        let line = range
            .into_iter()
            .find(|&line| self.lines[line].starts_with(&start))?;
        Some(self.lines[line][start.len()..].trim())
    }

    fn set_field(
        &mut self,
        range: Range<usize>,
        name: &str,
        value: &str,
        what: &str,
    ) -> io::Result<()> {
        let start = format!("**{name}:**");
        let line = range
            .into_iter()
            .find(|&line| self.lines[line].starts_with(&start))
            .ok_or_else(|| invalid(format!("{what} has no {start} line")))?;
        self.lines[line] = format!("{start} {value}");
        Ok(())
    }

    /// Replaces the text between the heading and the `**Status:**` line.
    fn set_description(&mut self, range: Range<usize>, text: &str, what: &str) -> io::Result<()> {
        let heading = range.start;
        let status = self
            .find_line(range, "**Status:**")
            .map_err(|_| invalid(format!("{what} has no **Status:** line")))?;
        self.lines.splice(
            heading + 1..status,
            [String::new(), text.to_string(), String::new()],
        );
        Ok(())
    }

    /// Inserts a rendered block before line `end`, with one blank line before it and, if more
    /// text follows, one after it.
    fn insert_block(&mut self, end: usize, text: &str) {
        let mut at = end;
        while at > 0 && self.lines[at - 1].trim().is_empty() {
            at -= 1;
        }
        let mut new = vec![String::new()];
        new.extend(lines_of(text));
        if at < self.lines.len() {
            new.push(String::new());
        }
        self.lines.splice(at..end, new);
    }
}

fn lines_of(text: &str) -> Vec<String> {
    text.lines().map(String::from).collect()
}

/// Checks free text: one line, not empty, not a heading or a `**<field>:**` line. Those would
/// make fake phases, features or statuses in the file.
fn one_line<'a>(text: &'a str, what: &str) -> io::Result<&'a str> {
    workspace::one_line(what, text)
        .ok()
        .filter(|t| !t.starts_with('#') && !(t.starts_with("**") && t.contains(":**")))
        .ok_or_else(|| {
            invalid(format!(
                "the {what} must be one line of text, not empty and not starting with # or \
                 **<field>:**"
            ))
        })
}

fn one_line_or_empty<'a>(text: Option<&'a str>, what: &str) -> io::Result<&'a str> {
    text.map_or(Ok(""), |text| one_line(text, what))
}

/// Fails if making `item` wait for `depends` would make a loop: `depends` is `item` itself,
/// or already waits for `item` through its own `Depends on` chain. `depends_of` reads one
/// step of the chain; at most `limit` steps are followed, so a loop written by hand ends.
fn check_no_loop<T: Copy + PartialEq>(
    item: T,
    depends: T,
    depends_of: impl Fn(T) -> Option<T>,
    label: impl Fn(T) -> String,
    limit: usize,
) -> io::Result<()> {
    if depends == item {
        return Err(invalid(format!("{} cannot depend on itself", label(item))));
    }
    let mut at = depends;
    for _ in 0..limit {
        match depends_of(at) {
            Some(next) if next == item => {
                return Err(invalid(format!(
                    "{} cannot depend on {}: {} already waits for {}",
                    label(item),
                    label(depends),
                    label(depends),
                    label(item)
                )));
            }
            Some(next) => at = next,
            None => break,
        }
    }
    Ok(())
}
