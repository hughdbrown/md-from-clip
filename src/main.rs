mod convert;

use std::error::Error;

use arboard::Clipboard;
use clap::Parser;

/// Convert formatted text on the clipboard to Markdown, in place.
///
/// Recognizes ASCII/box-drawing tables, non-'-' bullet points, and short
/// lines that introduce a paragraph (made into '##' headings).
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Print the Markdown to stdout instead of replacing the clipboard.
    #[arg(short, long)]
    print: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let mut clipboard = Clipboard::new().map_err(|e| format!("cannot open clipboard: {e}"))?;
    let text = clipboard
        .get_text()
        .map_err(|e| format!("clipboard has no text: {e}"))?;
    let markdown = convert::to_markdown(&text);
    if cli.print {
        print!("{markdown}");
    } else {
        clipboard
            .set_text(markdown)
            .map_err(|e| format!("cannot write clipboard: {e}"))?;
    }
    Ok(())
}
