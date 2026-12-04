//! Checks the ADRs in `docs/adr/` for the structure `docs/adr/template.md` sets out.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

const TEMPLATE: &str = "template.md";
const REQUIRED_SECTIONS: [&str; 4] = [
    "Context",
    "Decision",
    "Alternatives Rejected",
    "Consequences",
];
const OPTIONAL_SECTION: &str = "Open Questions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Proposed,
    Accepted,
    Superseded,
}

#[derive(Debug, PartialEq, Eq)]
struct Adr {
    status: Status,
    supersedes: Vec<u16>,
    superseded_by: Vec<u16>,
}

/// Reads every ADR in `dir` and returns one line per problem found.
pub fn check(dir: &Path) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .map_or_default(|name| name.to_string_lossy().into_owned());
        if name != TEMPLATE {
            let text = fs::read_to_string(&path)
                .map_err(|error| io::Error::new(error.kind(), format!("{name}: {error}")))?;
            files.push((name, text));
        }
    }
    files.sort();
    Ok(check_files(&files))
}

/// Checks ADRs given as file name and contents, sorted by file name.
fn check_files(files: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut adrs = BTreeMap::new();
    let mut expected: u16 = 1;

    for (name, text) in files {
        let Some(number) = file_number(name) else {
            problems.push(format!(
                "{name}: the file name must look like 0001-short-title.md"
            ));
            continue;
        };
        if number != expected {
            problems.push(format!(
                "{name}: expected ADR-{expected:04} next, because numbers must not repeat or skip"
            ));
        }
        expected = number.saturating_add(1);

        let mut found = Vec::new();
        if let Some(adr) = parse(number, text, &mut found) {
            adrs.insert(number, (name.as_str(), adr));
        }
        problems.extend(
            found
                .into_iter()
                .map(|problem| format!("{name}: {problem}")),
        );
    }

    for (number, (name, adr)) in &adrs {
        let found = check_supersession(*number, adr, &adrs);
        problems.extend(
            found
                .into_iter()
                .map(|problem| format!("{name}: {problem}")),
        );
    }
    problems
}

fn file_number(name: &str) -> Option<u16> {
    let (number, slug) = name.strip_suffix(".md")?.split_once('-')?;
    let kebab = slug.split('-').all(|word| {
        !word.is_empty()
            && word
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    });
    if kebab { adr_number(number) } else { None }
}

fn adr_number(text: &str) -> Option<u16> {
    if text.len() == 4 && text.bytes().all(|byte| byte.is_ascii_digit()) {
        text.parse().ok()
    } else {
        None
    }
}

fn parse(number: u16, text: &str, problems: &mut Vec<String>) -> Option<Adr> {
    let mut lines = text.lines();
    let front_matter = (
        lines.next(),
        lines.next().and_then(|line| field(line, "status")),
        lines.next().and_then(|line| field(line, "supersedes")),
        lines.next().and_then(|line| field(line, "superseded_by")),
        lines.next(),
    );
    let (Some("---"), Some(status), Some(supersedes), Some(superseded_by), Some("---")) =
        front_matter
    else {
        problems.push(
            "the front matter must hold status, supersedes, and superseded_by, in that order"
                .to_owned(),
        );
        return None;
    };

    let title = format!("# ADR-{number:04}: ");
    let heading = lines.find(|line| !line.is_empty()).unwrap_or_default();
    if heading.len() <= title.len() || !heading.starts_with(&title) {
        problems.push(format!("the title must start with \"{title}\""));
    }

    let mut in_code_block = false;
    let mut sections = Vec::new();
    for line in lines {
        if line.starts_with("```") {
            in_code_block = !in_code_block;
        } else if !in_code_block && let Some(section) = line.strip_prefix("## ") {
            sections.push(section);
        }
    }
    let required = sections
        .strip_suffix(&[OPTIONAL_SECTION])
        .unwrap_or(&sections);
    if required != REQUIRED_SECTIONS {
        problems.push(format!(
            "the sections must be {}, then an optional {OPTIONAL_SECTION}",
            REQUIRED_SECTIONS.join(", ")
        ));
    }

    let status = match status {
        "proposed" => Some(Status::Proposed),
        "accepted" => Some(Status::Accepted),
        "superseded" => Some(Status::Superseded),
        _ => {
            problems.push("status must be proposed, accepted, or superseded".to_owned());
            None
        }
    };
    let supersedes = numbers("supersedes", supersedes, problems);
    let superseded_by = numbers("superseded_by", superseded_by, problems);

    Some(Adr {
        status: status?,
        supersedes: supersedes?,
        superseded_by: superseded_by?,
    })
}

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    Some(line.strip_prefix(key)?.strip_prefix(':')?.trim())
}

fn numbers(key: &str, value: &str, problems: &mut Vec<String>) -> Option<Vec<u16>> {
    let parsed: Option<Vec<u16>> = value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(adr_number)
        .collect();
    if parsed.is_none() {
        problems.push(format!(
            "{key} must be empty or hold four-digit ADR numbers separated by commas"
        ));
    }
    parsed
}

fn check_supersession(number: u16, adr: &Adr, adrs: &BTreeMap<u16, (&str, Adr)>) -> Vec<String> {
    let mut problems = Vec::new();

    for older in &adr.supersedes {
        match adrs.get(older) {
            _ if *older == number => problems.push("an ADR can't supersede itself".to_owned()),
            None => problems.push(format!("supersedes ADR-{older:04}, which doesn't exist")),
            Some((_, other)) => {
                if adr.status != Status::Proposed && !other.superseded_by.contains(&number) {
                    problems.push(format!(
                        "supersedes ADR-{older:04}, which must list {number:04} in superseded_by"
                    ));
                }
            }
        }
    }

    for newer in &adr.superseded_by {
        match adrs.get(newer) {
            None => problems.push(format!("superseded by ADR-{newer:04}, which doesn't exist")),
            Some((_, other)) => {
                if !other.supersedes.contains(&number) {
                    problems.push(format!(
                        "superseded by ADR-{newer:04}, which must list {number:04} in supersedes"
                    ));
                } else if other.status == Status::Proposed {
                    problems.push(format!(
                        "superseded by ADR-{newer:04}, which is still proposed"
                    ));
                }
            }
        }
    }

    if (adr.status == Status::Superseded) == adr.superseded_by.is_empty() {
        problems
            .push("status must be superseded when superseded_by is set, and only then".to_owned());
    }
    problems
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn adr(number: u16, status: &str, supersedes: &str, superseded_by: &str) -> (String, String) {
        let name = format!("{number:04}-some-decision.md");
        let text = format!(
            "---\nstatus: {status}\nsupersedes: {supersedes}\nsuperseded_by: {superseded_by}\n\
             ---\n\n# ADR-{number:04}: Some Decision\n\n## Context\n\n## Decision\n\n\
             ## Alternatives Rejected\n\n## Consequences\n\n## Open Questions\n"
        );
        (name, text)
    }

    fn problems(files: &[(String, String)]) -> String {
        check_files(files).join("\n")
    }

    fn scratch_dir(label: &str) -> io::Result<PathBuf> {
        let dir = std::env::temp_dir().join(format!("xtask-adr-{label}-{}", std::process::id()));
        fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    #[test]
    fn reads_a_directory_and_skips_the_template() -> io::Result<()> {
        let dir = scratch_dir("reads")?;
        let (name, text) = adr(1, "accepted", "", "");
        fs::write(dir.join(name), text)?;
        fs::write(dir.join(TEMPLATE), "not an ADR")?;
        let clean = check(&dir)?;
        fs::write(dir.join("notes.md"), "")?;
        let dirty = check(&dir)?;
        fs::remove_dir_all(&dir)?;

        assert_eq!(clean, Vec::<String>::new());
        assert_eq!(dirty.len(), 1);
        Ok(())
    }

    #[test]
    fn names_the_file_it_cannot_read() -> io::Result<()> {
        let dir = scratch_dir("unreadable")?;
        fs::write(dir.join("0001-some-decision.md"), [0xff])?;
        let outcome = check(&dir);
        fs::remove_dir_all(&dir)?;

        let error = outcome.expect_err("invalid UTF-8 must not read as text");
        assert!(error.to_string().starts_with("0001-some-decision.md: "));
        Ok(())
    }

    #[test]
    fn accepts_a_valid_set() {
        let files = [
            adr(1, "superseded", "", "0003"),
            adr(2, "accepted", "", ""),
            adr(3, "accepted", "0001", ""),
            adr(4, "proposed", "0002", ""),
        ];
        assert_eq!(problems(&files), "");
    }

    #[test]
    fn rejects_bad_file_names() {
        for name in [
            "1-short.md",
            "0001-Short.md",
            "0001-.md",
            "0001-short.txt",
            "notes.md",
        ] {
            assert_eq!(file_number(name), None, "{name}");
        }
        assert_eq!(file_number("0012-crypto-suite-2.md"), Some(12));
    }

    #[test]
    fn rejects_skipped_and_repeated_numbers() {
        let skipped = [adr(1, "accepted", "", ""), adr(3, "accepted", "", "")];
        assert!(problems(&skipped).contains("expected ADR-0002 next"));

        let mut repeated = adr(1, "accepted", "", "");
        repeated.0 = "0001-another-decision.md".to_owned();
        let files = [repeated, adr(1, "accepted", "", "")];
        assert!(problems(&files).contains("expected ADR-0002 next"));
    }

    #[test]
    fn rejects_unknown_status() {
        let files = [adr(1, "draft", "", "")];
        assert!(problems(&files).contains("status must be proposed, accepted, or superseded"));
    }

    #[test]
    fn rejects_malformed_front_matter() {
        let (name, text) = adr(1, "accepted", "", "");
        let files = [(name, text.replace("supersedes: \n", ""))];
        assert!(problems(&files).contains("front matter"));
    }

    #[test]
    fn rejects_a_title_with_the_wrong_number() {
        let (name, text) = adr(1, "accepted", "", "");
        let files = [(name, text.replace("# ADR-0001", "# ADR-0002"))];
        assert!(problems(&files).contains("the title must start with"));
    }

    #[test]
    fn rejects_missing_and_extra_sections() {
        let (name, text) = adr(1, "accepted", "", "");
        let missing = [(name.clone(), text.replace("## Decision\n", ""))];
        assert!(problems(&missing).contains("the sections must be"));

        let extra = [(
            name,
            text.replace("## Decision\n", "## Decision\n\n## Notes\n"),
        )];
        assert!(problems(&extra).contains("the sections must be"));
    }

    #[test]
    fn ignores_headings_inside_code_blocks() {
        let (name, text) = adr(1, "accepted", "", "");
        let files = [(
            name,
            text.replace("## Decision\n", "## Decision\n\n```\n## Notes\n```\n"),
        )];
        assert_eq!(problems(&files), "");
    }

    #[test]
    fn rejects_one_sided_supersession() {
        let forward = [adr(1, "accepted", "", ""), adr(2, "accepted", "0001", "")];
        assert!(problems(&forward).contains("must list 0002 in superseded_by"));

        let backward = [adr(1, "superseded", "", "0002"), adr(2, "accepted", "", "")];
        assert!(problems(&backward).contains("must list 0001 in supersedes"));
    }

    #[test]
    fn rejects_supersession_by_a_proposed_adr() {
        let files = [
            adr(1, "superseded", "", "0002"),
            adr(2, "proposed", "0001", ""),
        ];
        assert!(problems(&files).contains("which is still proposed"));
    }

    #[test]
    fn rejects_status_that_disagrees_with_superseded_by() {
        let files = [adr(1, "superseded", "", "")];
        assert!(problems(&files).contains("status must be superseded when"));
    }

    #[test]
    fn rejects_references_to_missing_adrs_and_itself() {
        let files = [adr(1, "accepted", "0001, 0009", "")];
        let found = problems(&files);
        assert!(found.contains("can't supersede itself"));
        assert!(found.contains("supersedes ADR-0009, which doesn't exist"));
    }
}
