//! A document to and from Markdown.
//!
//! [`to_markdown`] writes one line per block, so text typed as lines reads
//! back as the same lines:
//!
//! | Document | Markdown |
//! |---|---|
//! | Bold, italic, strikethrough | `**bold**`, `*italic*`, `~~struck~~` |
//! | Underline | `<u>underlined</u>` |
//! | Link | `[text](address)` |
//! | A paragraph all in the huge size | `# Heading` |
//! | A paragraph all in the large size | `## Heading` |
//! | Bullet, numbered and quoted lines | `- item`, `1. item`, `> quoted` |
//! | An empty line | A blank line |
//!
//! Other sizes, and a size used for only part of a line, have no Markdown
//! form and are written as normal text. Characters Markdown would read as
//! formatting are escaped. Empty lines at the start and end are left out,
//! and an empty line keeps no list or quote of its own.
//!
//! [`from_markdown`] reads that back, and reads other Markdown closely
//! enough to keep what the editor can show. Headings of level three and
//! below take the large size. Code, images, tables and HTML the editor
//! cannot show are kept as their text. Every line break becomes a new line,
//! and nested lists are flattened.

use std::ops::Range;
use std::sync::Arc;

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use super::document::{Block, BlockKind, Document, Run, Size, Style, normalise_link};

/// Characters escaped wherever they appear in text.
const ESCAPED: [char; 9] = ['\\', '`', '*', '_', '[', ']', '<', '~', '&'];

/// Characters escaped at the start of a line, where they would start a
/// heading, a quote, a list or a rule.
const LEADING: [char; 5] = ['#', '>', '-', '+', '='];

fn escape_text(text: &str, out: &mut String) {
    for c in text.chars() {
        if ESCAPED.contains(&c) {
            out.push('\\');
        }
        out.push(c);
    }
}

/// Escapes what would make the start of a line more than text: a leading
/// marker character, or digits followed by `.` or `)`, as in `1999.`.
fn escape_line_start(line: &mut String) {
    if line.starts_with(LEADING) {
        line.insert(0, '\\');
        return;
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && line[digits..].starts_with(['.', ')']) {
        line.insert(digits, '\\');
    }
}

/// Spaces at either end of a line, which Markdown would drop, as character
/// references.
fn keep_edge_spaces(line: &str) -> String {
    let body = line.trim_matches(' ');
    if body.is_empty() {
        return "&#32;".repeat(line.len());
    }
    let leading = line.len() - line.trim_start_matches(' ').len();
    let trailing = line.len() - line.trim_end_matches(' ').len();
    format!(
        "{}{body}{}",
        "&#32;".repeat(leading),
        "&#32;".repeat(trailing)
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Mark {
    Link(Arc<str>),
    Bold,
    Italic,
    Strike,
    Underline,
}

/// How emphasis is written: as Markdown's own marks, or as inline HTML
/// where those would not be read back, as next to punctuation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spelling {
    Marks,
    Tags,
}

impl Mark {
    fn open(&self, spelling: Spelling) -> &'static str {
        match (self, spelling) {
            (Mark::Link(_), _) => "[",
            (Mark::Underline, _) => "<u>",
            (Mark::Bold, Spelling::Marks) => "**",
            (Mark::Italic, Spelling::Marks) => "*",
            (Mark::Strike, Spelling::Marks) => "~~",
            (Mark::Bold, Spelling::Tags) => "<strong>",
            (Mark::Italic, Spelling::Tags) => "<em>",
            (Mark::Strike, Spelling::Tags) => "<s>",
        }
    }

    fn close(&self, spelling: Spelling) -> String {
        match (self, spelling) {
            (Mark::Link(address), _) => format!("]({})", destination(address)),
            (Mark::Underline, _) => "</u>".into(),
            (Mark::Bold, Spelling::Marks) => "**".into(),
            (Mark::Italic, Spelling::Marks) => "*".into(),
            (Mark::Strike, Spelling::Marks) => "~~".into(),
            (Mark::Bold, Spelling::Tags) => "</strong>".into(),
            (Mark::Italic, Spelling::Tags) => "</em>".into(),
            (Mark::Strike, Spelling::Tags) => "</s>".into(),
        }
    }
}

/// A link address, in angle brackets when it holds characters that would
/// end it early.
fn destination(address: &str) -> String {
    if address.contains(['(', ')', ' ']) {
        format!("<{address}>")
    } else {
        address.to_owned()
    }
}

/// The marks a style needs, outermost first.
fn marks(style: &Style) -> Vec<Mark> {
    let mut marks = Vec::new();
    if let Some(link) = &style.link {
        marks.push(Mark::Link(link.clone()));
    }
    for (on, mark) in [
        (style.bold, Mark::Bold),
        (style.italic, Mark::Italic),
        (style.strikethrough, Mark::Strike),
        (style.underline, Mark::Underline),
    ] {
        if on {
            marks.push(mark);
        }
    }
    marks
}

/// A block's runs as Markdown. Spaces at the edge of a styled run go
/// outside its marks, since Markdown does not open or close emphasis next
/// to a space.
fn inline(runs: &[Run], spelling: Spelling) -> String {
    let mut out = String::new();
    let mut open: Vec<Mark> = Vec::new();
    let mut held = String::new();
    for run in runs {
        if run.text.is_empty() {
            continue;
        }
        let wanted = marks(&run.style);
        let keep = open.iter().zip(&wanted).take_while(|(a, b)| a == b).count();
        let closing = open.len() > keep;
        let opening = wanted.len() > keep;
        let body = run.text.trim_start_matches(' ');
        let leading = &run.text[..run.text.len() - body.len()];
        if closing {
            for mark in open.drain(keep..).rev() {
                out.push_str(&mark.close(spelling));
            }
        }
        out.push_str(&held);
        held.clear();
        if opening {
            out.push_str(leading);
        }
        let text = if opening { body } else { run.text.as_str() };
        if opening {
            for mark in wanted.into_iter().skip(keep) {
                out.push_str(mark.open(spelling));
                open.push(mark);
            }
        }
        let trimmed = text.trim_end_matches(' ');
        escape_text(trimmed, &mut out);
        held.push_str(&text[trimmed.len()..]);
    }
    for mark in open.iter().rev() {
        out.push_str(&mark.close(spelling));
    }
    out.push_str(&held);
    out
}

/// The size a whole block is written in, when it is one Markdown can say.
fn heading(block: &Block) -> Option<&'static str> {
    if block.kind() != BlockKind::Paragraph || block.is_empty() {
        return None;
    }
    let sizes = block.runs().iter().filter(|run| !run.text.is_empty());
    let mut sizes = sizes.map(|run| run.style.size);
    let first = sizes.next()?;
    if !sizes.all(|size| size == first) {
        return None;
    }
    match first {
        Size::Huge => Some("# "),
        Size::Large => Some("## "),
        Size::Small | Size::Normal => None,
    }
}

/// Runs without their size, for a heading whose size the marker carries.
fn normal_sized(block: &Block) -> Vec<Run> {
    block
        .runs()
        .iter()
        .map(|run| Run::new(run.text.clone(), run.style.clone().sized(Size::Normal)))
        .collect()
}

/// The group a block belongs to. A change of group needs a blank line
/// between them, or Markdown would join them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Group {
    Lines,
    Bullets,
    Numbers,
    Quote,
}

impl Group {
    fn of(kind: BlockKind) -> Self {
        match kind {
            BlockKind::Paragraph => Group::Lines,
            BlockKind::Bullet => Group::Bullets,
            BlockKind::Numbered => Group::Numbers,
            BlockKind::Quote => Group::Quote,
        }
    }
}

/// Whether two blocks have the same kind and text, with every character
/// but a space in the same style. Spaces at the edge of a mark are written
/// outside it, so their style may change.
fn reads_the_same(read: &Block, written: &Block) -> bool {
    fn styled(block: &Block) -> impl Iterator<Item = (char, Option<&Style>)> {
        block.runs().iter().flat_map(|run| {
            run.text
                .chars()
                .map(move |c| (c, (c != ' ').then_some(&run.style)))
        })
    }
    read.kind() == written.kind() && styled(read).eq(styled(written))
}

/// One block as a line of Markdown. `number` is shown before a numbered
/// item.
fn line(block: &Block, number: usize, spelling: Spelling) -> String {
    let (marker, runs) = match (block.kind(), heading(block)) {
        (BlockKind::Paragraph, Some(marker)) => (marker.to_owned(), normal_sized(block)),
        (BlockKind::Paragraph, None) => (String::new(), block.runs().to_vec()),
        (BlockKind::Bullet, _) => ("- ".to_owned(), block.runs().to_vec()),
        (BlockKind::Numbered, _) => (format!("{number}. "), block.runs().to_vec()),
        (BlockKind::Quote, _) => ("> ".to_owned(), block.runs().to_vec()),
    };
    let mut body = keep_edge_spaces(&inline(&runs, spelling));
    escape_line_start(&mut body);
    format!("{marker}{body}")
}

/// The document as Markdown, one line per block. A line whose marks would
/// not be read back as written, such as bold next to punctuation, spells
/// its emphasis as inline HTML instead.
pub fn to_markdown(document: &Document) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut previous: Option<Group> = None;
    for (index, block) in document.blocks().iter().enumerate() {
        if block.is_empty() {
            lines.push(String::new());
            continue;
        }
        let group = Group::of(block.kind());
        if previous.is_some_and(|previous| previous != group) {
            lines.push(String::new());
        }
        previous = Some(group);
        let number = document.number(index).unwrap_or(1);
        let marks = line(block, number, Spelling::Marks);
        let read = from_markdown(&marks);
        let reads_back = read.blocks().len() == 1 && reads_the_same(&read.blocks()[0], block);
        lines.push(if reads_back {
            marks
        } else {
            line(block, number, Spelling::Tags)
        });
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines.join("\n")
}

/// A style change made by one element.
#[derive(Debug, Clone)]
enum Change {
    Bold,
    Italic,
    Strike,
    Underline,
    Size(Size),
    Link(Option<Arc<str>>),
    /// Text that keeps its own lines, as code does.
    Lines,
    /// An element that changes nothing, kept so that its end matches.
    Plain,
}

impl Change {
    fn apply(&self, style: &mut Style) {
        match self {
            Change::Bold => style.bold = true,
            Change::Italic => style.italic = true,
            Change::Strike => style.strikethrough = true,
            Change::Underline => style.underline = true,
            Change::Size(size) => style.size = *size,
            Change::Link(link) => style.link = link.clone(),
            Change::Lines | Change::Plain => {}
        }
    }
}

struct Builder<'a> {
    source: &'a str,
    blocks: Vec<Block>,
    runs: Vec<Run>,
    kind: Option<BlockKind>,
    open: Vec<Change>,
    lists: Vec<BlockKind>,
    items: Vec<BlockKind>,
    quotes: usize,
    /// Where the last finished line ended in the source, and its group,
    /// until the next block starts.
    finished: Option<(usize, Group)>,
    /// How far through the source the text read so far reaches.
    reached: usize,
}

impl<'a> Builder<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            blocks: Vec::new(),
            runs: Vec::new(),
            kind: None,
            open: Vec::new(),
            lists: Vec::new(),
            items: Vec::new(),
            quotes: 0,
            finished: None,
            reached: 0,
        }
    }

    fn style(&self) -> Style {
        let mut style = Style::default();
        for change in &self.open {
            change.apply(&mut style);
        }
        style
    }

    fn context(&self) -> BlockKind {
        match self.items.last() {
            Some(kind) => *kind,
            None if self.quotes > 0 => BlockKind::Quote,
            None => BlockKind::Paragraph,
        }
    }

    fn push_text(&mut self, text: &str, at: &Range<usize>) {
        self.reached = self.reached.max(at.end);
        if text.is_empty() {
            return;
        }
        let keeps_lines = self
            .open
            .iter()
            .any(|change| matches!(change, Change::Lines));
        if keeps_lines {
            for (index, line) in text.split('\n').enumerate() {
                if index > 0 {
                    self.end_line();
                }
                if !line.is_empty() {
                    self.push_run(line);
                }
            }
            return;
        }
        self.push_run(text);
    }

    fn push_run(&mut self, text: &str) {
        let style = self.style();
        if self.kind.is_none() {
            self.kind = Some(self.context());
        }
        match self.runs.last_mut() {
            Some(run) if run.style == style => run.text.push_str(text),
            _ => self.runs.push(Run::new(text, style)),
        }
    }

    /// Ends the line being built, if one is.
    fn end_line(&mut self) {
        let Some(kind) = self.kind.take() else {
            return;
        };
        let runs = std::mem::take(&mut self.runs);
        self.blocks.push(Block::with_runs(kind, runs));
        self.finished = Some((self.reached, Group::of(kind)));
    }

    /// Starts a block at `start` in the source. Blank lines since the last
    /// block, beyond the one a change of group needs, are empty lines.
    fn start_block(&mut self, start: usize, kind: BlockKind) {
        self.end_line();
        let Some((end, previous)) = self.finished.take() else {
            return;
        };
        let between = self.source.get(end..start).unwrap_or_default();
        let mut lines = between.split('\n');
        lines.next();
        let mut middle: Vec<&str> = lines.collect();
        middle.pop();
        let blank = middle
            .iter()
            .filter(|line| line.chars().all(|c| c.is_whitespace() || c == '>'))
            .count();
        let needed = usize::from(previous != Group::of(kind));
        for _ in needed..blank {
            self.blocks.push(Block::new(BlockKind::Paragraph));
        }
    }

    fn start(&mut self, tag: Tag<'_>, at: &Range<usize>) {
        match tag {
            Tag::Paragraph => self.start_block(at.start, self.context()),
            Tag::Heading { level, .. } => {
                self.start_block(at.start, self.context());
                let size = match level {
                    HeadingLevel::H1 => Size::Huge,
                    _ => Size::Large,
                };
                self.open.push(Change::Size(size));
            }
            Tag::BlockQuote(_) => {
                self.end_line();
                self.quotes += 1;
            }
            Tag::List(first) => {
                self.end_line();
                let kind = if first.is_some() {
                    BlockKind::Numbered
                } else {
                    BlockKind::Bullet
                };
                self.lists.push(kind);
            }
            Tag::Item => {
                let kind = self.lists.last().copied().unwrap_or(BlockKind::Bullet);
                self.start_block(at.start, kind);
                self.items.push(kind);
            }
            Tag::CodeBlock(_) => {
                self.start_block(at.start, self.context());
                self.open.push(Change::Lines);
            }
            Tag::HtmlBlock => {
                self.start_block(at.start, self.context());
                self.open.push(Change::Lines);
            }
            Tag::Emphasis => self.open.push(Change::Italic),
            Tag::Strong => self.open.push(Change::Bold),
            Tag::Strikethrough => self.open.push(Change::Strike),
            Tag::Link { dest_url, .. } => {
                let link = normalise_link(&dest_url).map(Arc::from);
                self.open.push(Change::Link(link));
            }
            Tag::Image { .. } => self.open.push(Change::Plain),
            _ => self.open.push(Change::Plain),
        }
    }

    fn end(&mut self, tag: TagEnd, at: &Range<usize>) {
        match tag {
            TagEnd::Paragraph => self.end_line(),
            TagEnd::Heading(_) | TagEnd::CodeBlock | TagEnd::HtmlBlock => {
                self.end_line();
                self.open.pop();
            }
            TagEnd::BlockQuote(_) => {
                self.end_line();
                self.quotes = self.quotes.saturating_sub(1);
            }
            TagEnd::List(_) => {
                self.end_line();
                self.lists.pop();
            }
            TagEnd::Item => {
                self.end_line();
                self.items.pop();
            }
            TagEnd::Image => {
                self.open.pop();
                let source = self.source.get(at.clone()).unwrap_or_default();
                if let Some(address) = image_address(source) {
                    self.push_text(&format!(" ({address})"), at);
                }
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link => {
                self.open.pop();
            }
            _ => {
                self.open.pop();
            }
        }
    }

    /// Inline HTML for the marks the editor has, such as `<u>` and
    /// `<strong>`, is formatting. Anything else is kept as text.
    fn inline_html(&mut self, html: &str, at: &Range<usize>) {
        let tag = html.trim().to_ascii_lowercase();
        let (closing, name) = match tag.strip_prefix("</") {
            Some(name) => (true, name),
            None => (false, tag.strip_prefix('<').unwrap_or_default()),
        };
        let change = match name.strip_suffix('>') {
            Some("u" | "ins") => Change::Underline,
            Some("strong" | "b") => Change::Bold,
            Some("em" | "i") => Change::Italic,
            Some("s" | "del" | "strike") => Change::Strike,
            _ => {
                self.push_text(html, at);
                return;
            }
        };
        if !closing {
            self.open.push(change);
            return;
        }
        let same = std::mem::discriminant(&change);
        if let Some(index) = self
            .open
            .iter()
            .rposition(|open| std::mem::discriminant(open) == same)
        {
            self.open.remove(index);
        }
    }

    fn finish(mut self) -> Document {
        self.end_line();
        Document::from_blocks(self.blocks)
    }
}

/// The address of an image written as `![alt](address)`.
fn image_address(source: &str) -> Option<&str> {
    let start = source.rfind("](")? + 2;
    let address = source.get(start..source.len().checked_sub(1)?)?;
    let address = address.split_whitespace().next()?;
    Some(address.trim_start_matches('<').trim_end_matches('>'))
}

/// Reads Markdown into a document.
pub fn from_markdown(markdown: &str) -> Document {
    let mut builder = Builder::new(markdown);
    let parser = Parser::new_ext(markdown, Options::ENABLE_STRIKETHROUGH).into_offset_iter();
    for (event, at) in parser {
        match event {
            Event::Start(tag) => builder.start(tag, &at),
            Event::End(tag) => builder.end(tag, &at),
            Event::Text(text) | Event::Code(text) => builder.push_text(&text, &at),
            Event::InlineHtml(html) => builder.inline_html(&html, &at),
            Event::Html(html) => builder.push_text(&html, &at),
            Event::SoftBreak | Event::HardBreak => {
                builder.reached = builder.reached.max(at.end);
                builder.end_line();
                builder.finished = None;
            }
            Event::Rule => {
                builder.start_block(at.start, builder.context());
                builder.push_text("---", &at);
                builder.end_line();
            }
            _ => {}
        }
    }
    builder.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forms::rich_text_editor::document::Mark as Format;
    use crate::forms::rich_text_editor::html;

    fn styled(mark: Format) -> Style {
        Style::default().with(mark)
    }

    fn lines(document: &Document) -> Vec<String> {
        document.blocks().iter().map(Block::text).collect()
    }

    fn round_trips(document: &Document) {
        let markdown = to_markdown(document);
        assert_eq!(&from_markdown(&markdown), document, "through {markdown:?}");
    }

    #[test]
    fn each_mark_is_written_and_read_back() {
        let cases = [
            (Format::Bold, "bold", "a **bold** word"),
            (Format::Italic, "italic", "a *italic* word"),
            (Format::Strikethrough, "struck", "a ~~struck~~ word"),
            (Format::Underline, "underlined", "a <u>underlined</u> word"),
        ];
        for (mark, word, markdown) in cases {
            let document = Document::from_blocks([Block::with_runs(
                BlockKind::Paragraph,
                [
                    Run::plain("a "),
                    Run::new(word, styled(mark)),
                    Run::plain(" word"),
                ],
            )]);
            assert_eq!(to_markdown(&document), markdown);
            assert_eq!(from_markdown(markdown), document);
        }
    }

    #[test]
    fn marks_combine_and_change_inside_a_line() {
        let both = styled(Format::Bold).with(Format::Italic);
        let document = Document::from_blocks([Block::with_runs(
            BlockKind::Paragraph,
            [
                Run::new("both", both),
                Run::plain(" then "),
                Run::new("bold ", styled(Format::Bold)),
                Run::new(
                    "and struck",
                    styled(Format::Bold).with(Format::Strikethrough),
                ),
                Run::plain(" plain"),
            ],
        )]);
        round_trips(&document);
        assert_eq!(
            to_markdown(&document),
            "***both*** then **bold ~~and struck~~** plain"
        );
    }

    #[test]
    fn marks_that_touch_round_trip() {
        let document = Document::from_blocks([Block::with_runs(
            BlockKind::Paragraph,
            [
                Run::new("bold", styled(Format::Bold)),
                Run::new("italic", styled(Format::Italic)),
                Run::new("under", styled(Format::Underline)),
                Run::new("struck", styled(Format::Strikethrough)),
                Run::plain("mid"),
                Run::new("all", styled(Format::Bold).with(Format::Underline)),
            ],
        )]);
        round_trips(&document);
        let punctuation = Document::from_blocks([Block::with_runs(
            BlockKind::Paragraph,
            [
                Run::plain("see"),
                Run::new("(note)", styled(Format::Bold)),
                Run::plain("now and "),
                Run::new("*starred*", styled(Format::Italic)),
            ],
        )]);
        round_trips(&punctuation);
        assert!(to_markdown(&punctuation).contains("<strong>"));
    }

    #[test]
    fn emphasis_written_as_html_reads_as_formatting() {
        let document = from_markdown("<strong>b</strong> <em>i</em> <del>d</del> <b>also</b>");
        let runs = document.blocks()[0].runs();
        assert!(runs.iter().any(|run| run.text == "b" && run.style.bold));
        assert!(runs.iter().any(|run| run.text == "i" && run.style.italic));
        assert!(
            runs.iter()
                .any(|run| run.text == "d" && run.style.strikethrough)
        );
        assert!(runs.iter().any(|run| run.text == "also" && run.style.bold));
        assert_eq!(document.text(), "b i d also");
    }

    #[test]
    fn underline_inside_a_link_round_trips() {
        let link = Style::default().linked("mailto:team@example.com");
        let document = Document::from_blocks([Block::with_runs(
            BlockKind::Bullet,
            [
                Run::new("mail ", link.clone()),
                Run::new("us", link.with(Format::Underline)),
            ],
        )]);
        assert_eq!(
            to_markdown(&document),
            "- [mail <u>us</u>](mailto:team@example.com)"
        );
        round_trips(&document);
    }

    #[test]
    fn content_reads_and_writes_markdown() {
        let content = super::super::Content::with_markdown("# Agenda\n- **one**\n- two");
        assert_eq!(content.text(), "Agenda\none\ntwo");
        assert_eq!(content.markdown(), "# Agenda\n\n- **one**\n- two");
        assert_eq!(super::super::Content::new().markdown(), "");
    }

    #[test]
    fn spaces_at_the_edge_of_a_mark_go_outside_it() {
        let document = Document::from_blocks([Block::with_runs(
            BlockKind::Paragraph,
            [
                Run::plain("a"),
                Run::new(" bold ", styled(Format::Bold)),
                Run::plain("b"),
            ],
        )]);
        assert_eq!(to_markdown(&document), "a **bold** b");
        let read = from_markdown(&to_markdown(&document));
        assert_eq!(read.text(), "a bold b");
        let runs = read.blocks()[0].runs();
        assert!(runs.iter().any(|run| run.text == "bold" && run.style.bold));
    }

    #[test]
    fn links_keep_their_address_and_formatting() {
        let link = Style::default().linked("https://example.com/a?b=1");
        let document = Document::from_blocks([Block::with_runs(
            BlockKind::Paragraph,
            [
                Run::plain("see "),
                Run::new("the ", link.clone()),
                Run::new("board", link.clone().with(Format::Bold)),
                Run::plain(" now"),
            ],
        )]);
        assert_eq!(
            to_markdown(&document),
            "see [the **board**](https://example.com/a?b=1) now"
        );
        round_trips(&document);
    }

    #[test]
    fn an_address_with_brackets_is_written_in_angle_brackets() {
        let link = Style::default().linked("https://example.com/a_(b)");
        let document = Document::from_blocks([Block::with_runs(
            BlockKind::Paragraph,
            [Run::new("wiki", link)],
        )]);
        assert_eq!(
            to_markdown(&document),
            "[wiki](<https://example.com/a_(b)>)"
        );
        round_trips(&document);
    }

    #[test]
    fn an_unsafe_link_keeps_its_text_only() {
        let document = from_markdown("[click](javascript:alert(1)) here");
        assert_eq!(document.text(), "click here");
        assert!(
            document.blocks()[0]
                .runs()
                .iter()
                .all(|run| run.style.link.is_none())
        );
    }

    #[test]
    fn whole_lines_in_the_big_sizes_are_headings() {
        let document = Document::from_blocks([
            Block::with_runs(
                BlockKind::Paragraph,
                [Run::new("Agenda", Style::default().sized(Size::Huge))],
            ),
            Block::with_runs(
                BlockKind::Paragraph,
                [
                    Run::new("Before ", Style::default().sized(Size::Large)),
                    Run::new("it", styled(Format::Italic).sized(Size::Large)),
                ],
            ),
            Block::paragraph("Body"),
        ]);
        assert_eq!(to_markdown(&document), "# Agenda\n## Before *it*\nBody");
        round_trips(&document);
    }

    #[test]
    fn sizes_markdown_cannot_say_are_written_as_normal_text() {
        let document = Document::from_blocks([
            Block::with_runs(
                BlockKind::Paragraph,
                [Run::new("small", Style::default().sized(Size::Small))],
            ),
            Block::with_runs(
                BlockKind::Paragraph,
                [
                    Run::plain("mixed "),
                    Run::new("big", Style::default().sized(Size::Huge)),
                ],
            ),
        ]);
        assert_eq!(to_markdown(&document), "small\nmixed big");
    }

    #[test]
    fn lower_headings_read_as_the_large_size() {
        let document = from_markdown("### Three\n###### Six");
        for block in document.blocks() {
            assert!(block.runs().iter().all(|run| run.style.size == Size::Large));
        }
        assert_eq!(lines(&document), ["Three", "Six"]);
    }

    #[test]
    fn lists_and_quotes_round_trip() {
        let document = Document::from_blocks([
            Block::paragraph("Agenda"),
            Block::with_runs(BlockKind::Bullet, [Run::plain("one")]),
            Block::with_runs(BlockKind::Bullet, [Run::new("two", styled(Format::Bold))]),
            Block::with_runs(BlockKind::Numbered, [Run::plain("first")]),
            Block::with_runs(BlockKind::Numbered, [Run::plain("second")]),
            Block::with_runs(BlockKind::Quote, [Run::plain("quoted")]),
            Block::with_runs(BlockKind::Quote, [Run::plain("and more")]),
            Block::paragraph("After"),
        ]);
        assert_eq!(
            to_markdown(&document),
            "Agenda\n\n- one\n- **two**\n\n1. first\n2. second\n\n> quoted\n> and more\n\nAfter"
        );
        round_trips(&document);
    }

    #[test]
    fn nested_lists_are_flattened() {
        let document = from_markdown("- a\n  - nested\n- b\n\n1. x\n   1. y");
        assert_eq!(lines(&document), ["a", "nested", "b", "x", "y"]);
        let kinds: Vec<BlockKind> = document.blocks().iter().map(Block::kind).collect();
        assert_eq!(
            kinds,
            [
                BlockKind::Bullet,
                BlockKind::Bullet,
                BlockKind::Bullet,
                BlockKind::Numbered,
                BlockKind::Numbered
            ]
        );
    }

    #[test]
    fn plain_lines_come_back_as_the_same_lines() {
        let texts = [
            "one line",
            "two\nlines",
            "a\n\nblank between",
            "a\n\n\ntwo blank",
            "1999. was a year",
            "2) also a list marker",
            "# not a heading",
            "> not a quote",
            "- not a bullet",
            "+ nor this",
            "===",
            "---",
            "* * *",
            "stars * and _ underscores_ and [brackets] and \\ backslash",
            "<b>tags</b> & &amp; entities",
            "`ticks` and ~tildes~",
            "  indented by two",
            "    indented by four",
            "trailing spaces  ",
            "tab\tinside",
            "100% sure, 3*4 = 12",
        ];
        for text in texts {
            let document = Document::from_text(text);
            let markdown = to_markdown(&document);
            assert_eq!(
                from_markdown(&markdown),
                document,
                "{text:?} as {markdown:?}"
            );
        }
    }

    #[test]
    fn empty_lines_between_groups_are_kept() {
        let document = Document::from_blocks([
            Block::with_runs(BlockKind::Bullet, [Run::plain("a")]),
            Block::new(BlockKind::Paragraph),
            Block::paragraph("after a gap"),
            Block::new(BlockKind::Paragraph),
            Block::new(BlockKind::Paragraph),
            Block::with_runs(BlockKind::Quote, [Run::plain("q")]),
        ]);
        round_trips(&document);
    }

    #[test]
    fn nothing_reads_as_an_empty_document() {
        assert!(from_markdown("").is_empty());
        assert!(from_markdown("\n\n").is_empty());
        assert_eq!(to_markdown(&Document::new()), "");
    }

    #[test]
    fn markdown_the_editor_cannot_show_is_kept_as_text() {
        let document = from_markdown(
            "Use `cargo test` here\n\n```\nfn main() {}\nlet x = 1;\n```\n\n\
             ![diagram](https://example.com/d.png)\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n\
             <div>block html</div>\n\n***\n\nend <span>inline</span>",
        );
        let text = document.text();
        for kept in [
            "Use cargo test here",
            "fn main() {}",
            "let x = 1;",
            "diagram (https://example.com/d.png)",
            "| a | b |",
            "| 1 | 2 |",
            "<div>block html</div>",
            "---",
            "end <span>inline</span>",
        ] {
            assert!(text.contains(kept), "{kept:?} missing from {text:?}");
        }
    }

    #[test]
    fn markdown_written_elsewhere_reads_with_its_formatting() {
        let document = from_markdown(
            "Intro with __strong__ and _em_\nnext line\n\n* star bullet\n* second\n\n\
             3. starts at three\n4. four\n\n> quote line one\nlazy continuation",
        );
        assert_eq!(
            lines(&document),
            [
                "Intro with strong and em",
                "next line",
                "star bullet",
                "second",
                "starts at three",
                "four",
                "quote line one",
                "lazy continuation"
            ]
        );
        let first = document.blocks()[0].runs();
        assert!(
            first
                .iter()
                .any(|run| run.text == "strong" && run.style.bold)
        );
        assert!(first.iter().any(|run| run.text == "em" && run.style.italic));
        assert_eq!(document.blocks()[4].kind(), BlockKind::Numbered);
        assert_eq!(document.blocks()[7].kind(), BlockKind::Quote);
    }

    #[test]
    fn html_from_the_editor_comes_out_as_markdown() {
        let document = html::from_html(
            "<div>Hi <strong>there</strong></div><ul><li>item</li><li><em>it</em></li></ul>\
             <ol><li>first</li></ol><div><a href=\"https://example.com\">site</a></div>",
        );
        assert_eq!(
            to_markdown(&document),
            "Hi **there**\n\n- item\n- *it*\n\n1. first\n\n[site](https://example.com)"
        );
    }
}
