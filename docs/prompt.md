# Purpose
Make it easier to paste text as Markdown from a source that had formatting.

# Source data
Formatted text in clipboard:
- a table made with ASCII characters that can be converted to Markdown
- short line of text that introduces a paragraph or more on a topic -- it's a heading
- bullet points that do not use '-' to start line

# Destination text
Text is formatted to Markdown with:
- bullet points
- Github-style tables
- headings

# Source and destiunation
For now, the application reads from and writes to the clipboard.

# Stack
- Rust 1.100
- clap crate for command line processing

