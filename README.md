# md-from-clip

Turns formatted text on the clipboard into Markdown, in place. Copy text,
run `md-from-clip`, then paste.

## What it converts

- **Tables** drawn with ASCII or box-drawing characters become GitHub-style
  tables. MySQL style (`+---+`), grid tables with wrapped cells, psql style
  (`---+---`) and `┌─┬─┐` boxes all work. The first row is the header.
- **Bullets** that start with `•`, `◦`, `▪`, `●`, `*`, `–` and similar become `- `.
  Indentation is kept.
- **Headings**: a short line (60 characters or fewer, no ending `.`, `,`, `;`
  or `:`) that follows a blank line and comes before a longer line of prose
  becomes a `##` heading.

Other text is unchanged, and so is anything inside a ```` ``` ```` code fence.

## Usage

```sh
md-from-clip           # rewrite the clipboard
md-from-clip --print   # print the Markdown, leave the clipboard alone
md-from-clip --help
```

## Build and install

Needs Rust 1.100+ and [just](https://github.com/casey/just).

```sh
just test     # cargo test
just build    # release build in target/release
just deploy   # runs the tests, then installs to ~/.cargo/bin
```
