// Copyright (C) 2026 Martin Brozkeff Malec
// Licensed under the EUPL, Version 1.2.

use super::safe_events;
use pulldown_cmark::{Event, Tag, TagEnd};
use std::fmt::Write;

fn push_text(rtf: &mut String, text: &str) {
    // RTF Unicode escapes carry signed UTF-16 code units, including surrogates.
    for unit in text.encode_utf16() {
        match unit {
            0x0a => rtf.push_str("\\line "),
            0x09 => rtf.push_str("\\tab "),
            0x5c | 0x7b | 0x7d => {
                rtf.push('\\');
                rtf.push(char::from(unit as u8));
            }
            0x20..=0x7e => rtf.push(char::from(unit as u8)),
            _ => {
                let unit = if unit < 0x20 || unit == 0x7f {
                    0xfffd
                } else {
                    unit
                };
                let _ = write!(rtf, "\\u{}?", unit as i16);
            }
        }
    }
}

pub fn render_to_rtf(source: &str) -> String {
    let mut rtf = String::with_capacity(source.len().saturating_add(128));
    rtf.push_str(r"{\rtf1\ansi\deff0\uc1{\fonttbl{\f0 Segoe UI;}{\f1 Consolas;}}\fs20 ");
    let mut lists = Vec::new();
    for event in safe_events(source) {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                let size = 36 - 2 * level as u8;
                let _ = write!(rtf, "{{\\b\\fs{size} ");
            }
            Event::Start(Tag::List(start)) => lists.push(start),
            Event::Start(Tag::Item) => {
                for _ in 1..lists.len() {
                    rtf.push_str("\\tab ");
                }
                if let Some(Some(number)) = lists.last_mut() {
                    let _ = write!(rtf, "{number}. ");
                    *number = number.saturating_add(1);
                } else {
                    rtf.push_str("\\bullet ");
                }
            }
            Event::Start(Tag::Emphasis) => rtf.push_str("{\\i "),
            Event::Start(Tag::Strong | Tag::TableHead) => rtf.push_str("{\\b "),
            Event::Start(Tag::Strikethrough) => rtf.push_str("{\\strike "),
            Event::Start(Tag::CodeBlock(_)) => rtf.push_str("{\\f1 "),
            Event::Start(Tag::BlockQuote(_)) => rtf.push_str("{\\li360 "),
            Event::Start(Tag::FootnoteDefinition(label)) | Event::FootnoteReference(label) => {
                rtf.push('[');
                push_text(&mut rtf, &label);
                rtf.push(']');
            }
            Event::End(TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough) => rtf.push('}'),
            Event::End(TagEnd::Heading(_) | TagEnd::TableHead | TagEnd::CodeBlock) => {
                rtf.push_str("}\\par\n");
            }
            Event::End(TagEnd::BlockQuote(_)) => rtf.push_str("\\par}\n"),
            Event::End(TagEnd::List(_)) => {
                lists.pop();
            }
            Event::End(
                TagEnd::Paragraph | TagEnd::Item | TagEnd::TableRow | TagEnd::FootnoteDefinition,
            ) => {
                rtf.push_str("\\par\n");
            }
            Event::End(TagEnd::TableCell) => rtf.push_str("\\tab "),
            Event::Text(text) => push_text(&mut rtf, &text),
            Event::Code(code) => {
                rtf.push_str("{\\f1 ");
                push_text(&mut rtf, &code);
                rtf.push('}');
            }
            Event::SoftBreak => rtf.push(' '),
            Event::HardBreak => rtf.push_str("\\line "),
            Event::Rule => rtf.push_str("\\par ---\\par\n"),
            _ => {}
        }
    }
    rtf.push('}');
    rtf
}
