//! Convert plain text copied from a formatted source into Markdown.
//!
//! Three things are recognized: ASCII / box-drawing tables, bullet points
//! that use a character other than '-', and short lines that introduce a
//! paragraph (headings). Everything else passes through unchanged, and
//! nothing inside a ``` code fence is touched.

const BULLETS: &[char] = &[
    '•', '◦', '▪', '▫', '●', '○', '■', '□', '‣', '⁃', '∙', '·', '*', '–', '—', '►', '▸', '➢', '✓',
];
const VERTICALS: &[char] = &['|', '│', '┃', '║'];
const BORDER_CHARS: &str = "+-=|:─━═│┃║┼┬┴├┤┌┐└┘╪╞╡╤╧╔╗╚╝╠╣╦╩╬ ";
const HEADING_MAX_CHARS: usize = 60;

pub fn to_markdown(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<String> = Vec::new();
    let mut in_fence = false;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
        }
        if in_fence || line.trim_start().starts_with("```") {
            out.push(line.to_string());
            i += 1;
            continue;
        }
        let table_end = table_block_end(&lines, i);
        if table_end > i {
            ensure_blank(&mut out);
            out.extend(table_to_markdown(&lines[i..table_end]));
            out.push(String::new());
            i = table_end;
            continue;
        }
        if let Some(item) = bullet(line) {
            out.push(item);
        } else if is_heading(&lines, i, &out) {
            out.push(format!("## {}", line.trim()));
            if lines.get(i + 1).is_some_and(|next| !next.trim().is_empty()) {
                out.push(String::new());
            }
        } else if !(line.trim().is_empty() && out.last().is_some_and(|l| l.is_empty())) {
            out.push(line.to_string());
        }
        i += 1;
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    let mut result = out.join("\n");
    if text.ends_with('\n') {
        result.push('\n');
    }
    result
}

fn ensure_blank(out: &mut Vec<String>) {
    if out.last().is_some_and(|l| !l.trim().is_empty()) {
        out.push(String::new());
    }
}

fn bullet(line: &str) -> Option<String> {
    let body = line.trim_start();
    let indent = &line[..line.len() - body.len()];
    let mut chars = body.chars();
    let first = chars.next()?;
    let rest = chars.as_str();
    if !BULLETS.contains(&first) || !rest.starts_with(char::is_whitespace) || rest.trim().is_empty()
    {
        return None;
    }
    Some(format!("{indent}- {}", rest.trim()))
}

fn is_border(line: &str) -> bool {
    let t = line.trim();
    t.chars()
        .filter(|c| matches!(c, '-' | '=' | '─' | '━' | '═'))
        .count()
        >= 3
        && t.chars().all(|c| BORDER_CHARS.contains(c))
}

fn is_row(line: &str) -> bool {
    !is_border(line) && line.contains(VERTICALS)
}

/// Returns the index one past the table starting at `start`, or `start` if none.
/// A table needs at least one border line and two rows, to avoid catching
/// stray lines that merely contain a '|'.
fn table_block_end(lines: &[&str], start: usize) -> usize {
    let end = start
        + lines[start..]
            .iter()
            .take_while(|l| is_border(l) || is_row(l))
            .count();
    let block = &lines[start..end];
    let borders = block.iter().filter(|l| is_border(l)).count();
    if borders >= 1 && block.len() - borders >= 2 {
        end
    } else {
        start
    }
}

fn cells(line: &str) -> Vec<String> {
    let t = line.trim().replace(VERTICALS, "|");
    let t = t.strip_prefix('|').unwrap_or(&t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(|c| c.trim().to_string()).collect()
}

fn table_to_markdown(block: &[&str]) -> Vec<String> {
    // Grid tables put a border between every row, so the lines between two
    // borders are one row whose cells wrapped; otherwise each line is a row.
    let grid = block.iter().filter(|l| is_border(l)).count() > 3;
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut pending: Option<Vec<String>> = None;
    for line in block {
        if is_border(line) {
            rows.extend(pending.take());
            continue;
        }
        let row = cells(line);
        match pending.as_mut() {
            Some(acc) if grid => {
                for (k, cell) in row.into_iter().enumerate() {
                    if k >= acc.len() {
                        acc.push(cell);
                    } else if !cell.is_empty() {
                        if !acc[k].is_empty() {
                            acc[k].push(' ');
                        }
                        acc[k].push_str(&cell);
                    }
                }
            }
            _ => {
                rows.extend(pending.take());
                pending = Some(row);
            }
        }
    }
    rows.extend(pending);

    let ncols = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut widths = vec![3; ncols];
    for row in &mut rows {
        row.resize(ncols, String::new());
        for (w, cell) in widths.iter_mut().zip(row.iter()) {
            *w = (*w).max(cell.chars().count());
        }
    }
    let render = |row: &[String]| {
        let padded: Vec<String> = row
            .iter()
            .zip(&widths)
            .map(|(c, &w)| format!("{c:<w$}"))
            .collect();
        format!("| {} |", padded.join(" | "))
    };
    let mut out: Vec<String> = Vec::with_capacity(rows.len() + 1);
    for (n, row) in rows.iter().enumerate() {
        out.push(render(row));
        if n == 0 {
            let dashes: Vec<String> = widths.iter().map(|&w| "-".repeat(w)).collect();
            out.push(format!("| {} |", dashes.join(" | ")));
        }
    }
    out
}

fn is_plain(line: &str) -> bool {
    let t = line.trim_start();
    !t.is_empty()
        && bullet(line).is_none()
        && !is_border(line)
        && !is_row(line)
        && !t.starts_with(['#', '>', '-', '+', '`'])
        && !t
            .split_once(['.', ')'])
            .is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// A heading is a short plain line, after a blank line (or at the start),
/// with no closing punctuation, followed by a longer line of prose.
fn is_heading(lines: &[&str], i: usize, out: &[String]) -> bool {
    let line = lines[i].trim();
    if !is_plain(line)
        || line.chars().count() > HEADING_MAX_CHARS
        || line.ends_with(['.', ',', ';', ':'])
        || out.last().is_some_and(|l| !l.trim().is_empty())
    {
        return false;
    }
    let Some(next) = lines[i + 1..]
        .iter()
        .map(|l| l.trim())
        .find(|l| !l.is_empty())
    else {
        return false;
    };
    is_plain(next)
        && next.chars().count() > line.chars().count()
        && (next.ends_with(['.', '!', '?', ':']) || next.contains(". "))
}

#[cfg(test)]
mod tests {
    use super::to_markdown;

    #[test]
    fn converts_bullets_keeping_indent() {
        let input = "• one\n    ◦ two\n▪\tthree\n";
        assert_eq!(to_markdown(input), "- one\n    - two\n- three\n");
    }

    #[test]
    fn leaves_dash_and_math_alone() {
        let input = "- already\n2 * 3 = 6\n";
        assert_eq!(to_markdown(input), input);
    }

    #[test]
    fn converts_mysql_style_table() {
        let input = "\
+----+-------+
| id | name  |
+----+-------+
| 1  | alpha |
| 2  | b     |
+----+-------+
";
        let want = "\
| id  | name  |
| --- | ----- |
| 1   | alpha |
| 2   | b     |
";
        assert_eq!(to_markdown(input), want);
    }

    #[test]
    fn merges_wrapped_cells_in_grid_table() {
        let input = "\
+-----+-----------+
| k   | v         |
+=====+===========+
| a   | long text |
|     | continued |
+-----+-----------+
| b   | short     |
+-----+-----------+";
        let want = "\
| k   | v                   |
| --- | ------------------- |
| a   | long text continued |
| b   | short               |";
        assert_eq!(to_markdown(input), want);
    }

    #[test]
    fn converts_box_drawing_and_psql_tables() {
        let boxed = "┌───┬───┐\n│ a │ b │\n├───┼───┤\n│ 1 │ 2 │\n└───┴───┘";
        let psql = " a | b\n---+---\n 1 | 2";
        let want = "| a   | b   |\n| --- | --- |\n| 1   | 2   |";
        assert_eq!(to_markdown(boxed), want);
        assert_eq!(to_markdown(psql), want);
    }

    #[test]
    fn table_gets_blank_lines_around_it() {
        let input = "Intro text.\n+---+---+\n| a | b |\n+---+---+\n| 1 | 2 |\n+---+---+\nAfter.";
        let want = "Intro text.\n\n| a   | b   |\n| --- | --- |\n| 1   | 2   |\n\nAfter.";
        assert_eq!(to_markdown(input), want);
    }

    #[test]
    fn detects_heading_before_paragraph() {
        let input = "Getting started\nInstall the tool first. Then run it.\n\nUsage notes\n\nRun it with no arguments.";
        let want = "## Getting started\n\nInstall the tool first. Then run it.\n\n## Usage notes\n\nRun it with no arguments.";
        assert_eq!(to_markdown(input), want);
    }

    #[test]
    fn no_heading_mid_paragraph_or_for_short_lines() {
        let input = "Some prose here.\nShort line\nA much longer line of real prose follows.\n\nName\nStreet";
        assert_eq!(to_markdown(input), input);
    }

    #[test]
    fn code_fence_is_untouched() {
        let input = "```\n• not a bullet\n| a | b |\n+---+---+\n| 1 | 2 |\n```";
        assert_eq!(to_markdown(input), input);
    }
}
