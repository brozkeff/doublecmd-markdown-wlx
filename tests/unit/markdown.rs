use super::render_to_html;

#[test]
fn empty_input_still_returns_a_complete_document() {
    let html = render_to_html("");
    assert!(html.starts_with("<!doctype html>"));
    assert!(html.ends_with("</body></html>"));
}

#[test]
fn renders_commonmark_and_gfm_extensions() {
    let html = render_to_html(
        "# Heading\n\n~~old~~ **bold**\n\n| A | B |\n| - | - |\n| 1 | 2 |\n\n- [x] done\n- [ ] todo\n",
    );

    assert!(html.contains("<h1>Heading</h1>"));
    assert!(html.contains("<del>old</del>"));
    assert!(html.contains("<strong>bold</strong>"));
    assert!(html.contains("<table>"));
    assert!(html.contains("[x] done"));
    assert!(html.contains("[ ] todo"));
}

#[test]
fn renders_footnotes_without_external_destinations() {
    let html = render_to_html("Text[^note].\n\n[^note]: Footnote text.\n");

    assert!(html.contains("Footnote text."));
    assert!(html.contains("href=\"#"));
    assert!(!html.contains("https://"));
}

#[test]
fn renders_raw_html_as_escaped_text() {
    let html = render_to_html("<script>alert(1)</script>\n<img src=x onerror=alert(1)>\n");

    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(html.contains("&lt;img src=x onerror=alert(1)&gt;"));
    assert!(!html.contains("<script"));
    assert!(!html.contains("<img"));
}

#[test]
fn renders_links_as_text_and_images_as_alt_text() {
    let html = render_to_html(
        "[external label](https://example.test) [unsafe label](javascript:alert(1)) ![image alt](https://example.test/image.png)\n",
    );

    assert!(html.contains("external label"));
    assert!(html.contains("unsafe label"));
    assert!(html.contains("image alt"));
    assert!(!html.contains("href=\"https://"));
    assert!(!html.contains("href=\"javascript:"));
    assert!(!html.contains("src=\""));
}
#[test]
fn rich_text_preserves_formatting_and_escapes_rtf_controls() {
    let rtf = super::rtf::render_to_rtf(
        "# Heading\n\n**bold** and *italic*\n\n![alt](https://example.com/image)\n\n\
         [label](https://example.com/link)\n\n<iframe src=\"remote\"></iframe>\n\n\
         \x60{\\object} 🦀\x60",
    );
    assert!(rtf.starts_with(r"{\rtf1"));
    assert!(rtf.contains(r"{\b\fs34 Heading}\par"));
    assert!(rtf.contains(r"{\b bold} and {\i italic}"));
    assert!(rtf.contains("alt"));
    assert!(rtf.contains("label"));
    assert!(rtf.contains("<iframe"));
    assert!(!rtf.contains("https://example.com/"));
    assert!(rtf.contains(r"\{\\object\} \u-10178?\u-8832?"));
}
