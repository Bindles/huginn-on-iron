use super::*;

fn rc(input: &str) -> String {
    Markdown::with_options(Extensions::default(), RenderOptions::redcarpet_defaults()).render(input)
}

fn with(input: &str, extensions: Extensions, options: RenderOptions) -> String {
    Markdown::with_options(extensions, options).render(input)
}

fn html() -> RenderOptions {
    RenderOptions::redcarpet_defaults()
}

#[test]
fn simple_inline_and_ints_emphasis() {
    assert_eq!(rc("Hello World."), "<p>Hello World.</p>\n");
    assert_eq!(rc("_Hello World_!"), "<p><em>Hello World</em>!</p>\n");
    assert_eq!(
        with(
            "foo_bar_baz",
            Extensions::default().with_no_intra_emphasis(),
            html()
        ),
        "<p>foo_bar_baz</p>\n"
    );
    assert_eq!(rc("foo_bar_baz"), "<p>foo<em>bar</em>baz</p>\n");
    let out = with(
        "_start _ foo_bar bar_baz _ end_ *italic* **bold** <a>_blah_</a>",
        Extensions::default().with_no_intra_emphasis(),
        html(),
    );
    assert_eq!(
        out,
        "<p><em>start _ foo_bar bar_baz _ end</em> <em>italic</em> <strong>bold</strong> <a><em>blah</em></a></p>\n"
    );
    assert_eq!(
        rc("Run 'rake radiant:extensions:rbac_base:migrate'"),
        "<p>Run &#39;rake radiant:extensions:rbac_base:migrate&#39;</p>\n"
    );
}

#[test]
fn url_and_quote_rendering() {
    assert_eq!(
        rc("[Page 2](/search?query=Markdown+Test&page=2)"),
        "<p><a href=\"/search?query=Markdown+Test&page=2\">Page 2</a></p>\n"
    );
    assert_eq!(
        rc("[/?a=b&c=d](/?a=b&c=d)"),
        "<p><a href=\"/?a=b&c=d\">/?a=b&amp;c=d</a></p>\n"
    );
    assert_eq!(
        rc("[This'link\"is](http://example.net/)"),
        "<p><a href=\"http://example.net/\">This&#39;link&quot;is</a></p>\n"
    );
    assert_eq!(
        rc("The [bash man page](man:bash(1))!"),
        "<p>The <a href=\"man:bash(1)\">bash man page</a>!</p>\n"
    );
    assert_eq!(
        rc("[bad](javascript:alert('x'))"),
        "<p>[bad](javascript:alert(&#39;x&#39;))</p>\n"
    );
}

#[test]
fn html_raw_escape_and_filter() {
    let source = "Through <em>NO</em> <script>DOUBLE NO</script>\n\n<script>BAD</script>\n\n<img src=\"/favicon.ico\" />";
    assert_eq!(
        with(source, Extensions::default(), RenderOptions::default()),
        "<p>Through &lt;em&gt;NO&lt;/em&gt; &lt;script&gt;DOUBLE NO&lt;/script&gt;</p>\n\n<p>&lt;script&gt;BAD&lt;/script&gt;</p>\n\n<p>&lt;img src=&quot;/favicon.ico&quot; /&gt;</p>\n"
    );
    assert_eq!(
        with(
            "Through <em>NO</em> <script>DOUBLE NO</script>",
            Extensions::default(),
            html().with_filter_html(true)
        ),
        "<p>Through NO DOUBLE NO</p>\n"
    );
    assert_eq!(
        with(
            "Lorem,  \nipsum\n",
            Extensions::default(),
            html().with_filter_html(true)
        ),
        "<p>Lorem,<br>\nipsum</p>\n"
    );
    assert_eq!(
        rc("before\n\n<div>\n  foo\n</div>\n\nafter"),
        "<p>before</p>\n\n<div>\n  foo\n</div>\n\n<p>after</p>\n"
    );
    assert_eq!(
        rc("Para 1\n\n<div><pre>HTML block\n</pre></div>\n\nPara 2 [Link](#anchor)"),
        "<p>Para 1</p>\n\n<div><pre>HTML block\n</pre></div>\n\n<p>Para 2 <a href=\"#anchor\">Link</a></p>\n"
    );
    assert_eq!(rc("<i>after</i>"), "<p><i>after</i></p>\n");
    assert_eq!(
        with(
            "Things to watch out for\n<ul>\n<li>Blah</li>\n</ul>",
            Extensions::default().with_lax_spacing(),
            html()
        ),
        "<p>Things to watch out for</p>\n\n<ul>\n<li>Blah</li>\n</ul>\n"
    );
    assert_eq!(
        with(
            "<style> foo { bar: baz; } </style>",
            Extensions::default(),
            html().with_no_styles(true)
        ),
        ""
    );
}

#[test]
fn headings_setext_and_toc_ids() {
    let text = "The Ant-Sugar Tales \n=================== \n\nBy Candice Yellowflower   \n";
    assert_eq!(
        rc(text),
        "<h1>The Ant-Sugar Tales </h1>\n\n<p>By Candice Yellowflower   </p>\n"
    );
    assert_eq!(rc("-\n\n="), "<p>-</p>\n\n<p>=</p>\n");
    assert_eq!(
        rc("### Hello [GitHub](http://github.com)"),
        "<h3>Hello <a href=\"http://github.com\">GitHub</a></h3>\n"
    );
    assert_eq!(
        with(
            "# Glühlampe",
            Extensions::default(),
            html().with_toc_data(true)
        ),
        "<h1 id=\"gl-hlampe\">Glühlampe</h1>\n"
    );
    assert_eq!(
        with(
            "# Foo's & Bar's",
            Extensions::default(),
            html().with_toc_data(true)
        ),
        "<h1 id=\"foos-bars\">Foo&#39;s &amp; Bar&#39;s</h1>\n"
    );
    let utf8 = with(
        "# 見出し",
        Extensions::default(),
        html().with_toc_data(true),
    );
    if usize::BITS == 64 {
        assert_eq!(utf8, "<h1 id=\"part-37870bfa194139f\">見出し</h1>\n");
    } else {
        assert_eq!(utf8, "<h1 id=\"part-a194139f\">見出し</h1>\n");
    }
}

#[test]
fn lists_nested_and_loose() {
    assert_eq!(
        rc("* a\n* b\n* c\n\nThis paragraph is not part of the list."),
        "<ul>\n<li>a</li>\n<li>b</li>\n<li>c</li>\n</ul>\n\n<p>This paragraph is not part of the list.</p>\n"
    );
    let out = rc("* **`ABC`** or **`DEF`**\n* Foo bar");
    assert_eq!(
        out,
        "<ul>\n<li><strong><code>ABC</code></strong> or <strong><code>DEF</code></strong></li>\n<li>Foo bar</li>\n</ul>\n"
    );
    assert_eq!(
        rc("1. one\n2. two"),
        "<ol>\n<li>one</li>\n<li>two</li>\n</ol>\n"
    );
}

#[test]
fn fenced_and_indented_code() {
    let text =
        "This is a simple test\n\n~~~~~\nThis is some awesome code\n    with tabs and shit\n~~~\n";
    assert!(!rc(text).contains("<code"));
    let fenced = with(
        text,
        Extensions::default().with_fenced_code_blocks(),
        html(),
    );
    assert!(fenced.contains("<pre><code>"));
    let no_space = "foo\nbar\n```\nsome\ncode\n```\nbaz";
    assert!(with(
        no_space,
        Extensions::default()
            .with_fenced_code_blocks()
            .with_lax_spacing(),
        html()
    )
    .contains("<pre><code>"));
    assert!(!with(
        no_space,
        Extensions::default().with_fenced_code_blocks(),
        html()
    )
    .contains("<pre><code>"));
    assert_eq!(
        with(
            "```{rust,no_run}\nx = 'foo'\n```",
            Extensions::default().with_fenced_code_blocks(),
            html()
        ),
        "<pre><code class=\"rust,no_run\">x = &#39;foo&#39;\n</code></pre>\n"
    );
    assert_eq!(
        with(
            "    This is a code block\n    This is a link [[1]] inside\n",
            Extensions::default(),
            html()
        ),
        "<pre><code>This is a code block\nThis is a link [[1]] inside\n</code></pre>\n"
    );
    let indented = "This is a simple text\n\n    This is some awesome code\n    with shit\n\nAnd this is again a simple text";
    assert!(rc(indented).contains("<code"));
    assert!(!with(
        indented,
        Extensions::default().with_disable_indented_code_blocks(),
        html()
    )
    .contains("<code"));
    let refs = "This is normal text\n\n    Link to [Google][1]\n\n    [1]: http://google.com";
    assert!(with(
        refs,
        Extensions::default().with_fenced_code_blocks(),
        html()
    )
    .contains("[1]: http://google.com"));
    assert_eq!(
        rc("[`text](https://one.example)`](https://two.example)"),
        "<p><a href=\"https://two.example\"><code>text](https://one.example)</code></a></p>\n"
    );
    assert_eq!(rc("[foo`](/uri)`"), "<p>[foo<code>](/uri)</code></p>\n");
    assert_eq!(rc("[a\\`](/one)"), "<p><a href=\"/one\">a`</a></p>\n");
    assert_eq!(
        rc("[foo`bar](/uri)"),
        "<p><a href=\"/uri\">foo`bar</a></p>\n"
    );
    assert_eq!(
        rc("[`x](/one)`][ref]\n\n[ref]: /two"),
        "<p><a href=\"/two\"><code>x](/one)</code></a></p>\n"
    );
    assert_eq!(
        rc("![`x](/one)`](/two)"),
        "<p><img src=\"/two\" alt=\"`x](/one)`\"></p>\n"
    );
    assert_eq!(
        rc("```rust\nfn main() {}\n```"),
        "<p><code>rust\nfn main() {}\n</code></p>\n"
    );
}

#[test]
fn tables_and_extra_inline_extensions() {
    let basic = "aaa | bbbb\n-----|------\nhello|sailor";
    assert!(!rc(basic).contains("<table"));
    let table = with(basic, Extensions::default().with_tables(), html());
    assert!(table.contains("<table><thead>"));
    assert!(table.contains("<th>aaa</th>"));
    assert!(table.contains("<td>hello</td>"));
    let org = "| aaa | bbbb |\n|-----+------|\n|hello|sailor|";
    assert!(!rc(org).contains("<table"));
    assert!(with(org, Extensions::default().with_tables(), html()).contains("<table"));
    let aligned = "| Left | Centre | Right |\n| :--- | :---: | ---: |\n| a | b | c |";
    let rendered = with(aligned, Extensions::default().with_tables(), html());
    assert!(rendered.contains("<th style=\"text-align: left\">Left</th>"));
    assert!(rendered.contains("<th style=\"text-align: center\">Centre</th>"));
    assert!(rendered.contains("<th style=\"text-align: right\">Right</th>"));

    let extra = "this is *some* text that is _underlined_. ___boom___";
    let under = with(extra, Extensions::default().with_underline(), html());
    assert!(under.contains("<u>underlined</u>"));
    assert!(under.contains("<em>some</em>"));
    assert!(!rc(extra).contains("<u>underlined</u>"));

    let strike = with(
        "this is ~some~ striked ~~text~~",
        Extensions::default().with_strikethrough(),
        html(),
    );
    assert!(strike.contains("<del>text</del>"));
    assert!(strike.contains("~some~"));
    assert!(!strike.contains("<del>some</del>"));
    let mark = with(
        "this is ==highlighted==",
        Extensions::default().with_highlight(),
        html(),
    );
    assert!(mark.contains("<mark>highlighted</mark>"));
    assert_eq!(
        with(
            "this is a \"quote\"",
            Extensions::default().with_quote(),
            html()
        ),
        "<p>this is a <q>quote</q></p>\n"
    );
    assert_eq!(
        with(
            "We are not \"<svg/onload=pwned>\"",
            Extensions::default().with_quote(),
            html().with_escape_html(true)
        ),
        "<p>We are not <q>&lt;svg/onload=pwned&gt;</q></p>\n"
    );
    assert_eq!(
        with(
            "We are not \"<svg/onload=pwned>\"",
            Extensions::default().with_quote(),
            html()
        ),
        "<p>We are not <q><svg/onload=pwned></q></p>\n"
    );
    assert_eq!(
        with(
            "x^2 and y^(a+b)",
            Extensions::default().with_superscript(),
            html()
        ),
        "<p>x<sup>2</sup> and y<sup>a+b</sup></p>\n"
    );
    let escaped_pipes = "| a\\|b | c |\n| - | - |\n| x\\|y | z |";
    let out = with(escaped_pipes, Extensions::default().with_tables(), html());
    assert!(out.contains("<th>a|b</th>\n<th>c</th>\n</tr>"));
    assert!(out.contains("<td>x|y</td>\n<td>z</td>"));
    let code_pipe = "| a | b |\n| - | - |\n| `x\\|[click](javascript:alert(1))` | y |";
    let out = with(code_pipe, Extensions::default().with_tables(), html());
    assert!(out.contains("<td><code>x|[click](javascript:alert(1))</code></td>\n<td>y</td>"));
}

#[test]
fn autolinks() {
    let opts = Extensions::default().with_autolink();
    let out = with(
        "Uri ftp://user:pass@example.com/. Email foo@bar.com and link http://bar.com",
        opts,
        html(),
    );
    assert!(
        out.contains("<a href=\"ftp://user:pass@example.com/\">ftp://user:pass@example.com/</a>"),
        "{out}"
    );
    assert!(out.contains("mailto:foo@bar.com"));
    assert!(out.contains("<a href=\"http://bar.com\">"));
    let short = with(
        "Example of uri ftp://auto/short/domains. Email auto@l.n and link http://a/u/t/o/s/h/o/r/t",
        opts,
        html(),
    );
    assert!(short.contains("<a href=\"ftp://auto/short/domains\">ftp://auto/short/domains</a>"));
    assert!(short.contains("mailto:auto@l.n"));
    assert!(short.contains("<a href=\"http://a/u/t/o/s/h/o/r/t\">http://a/u/t/o/s/h/o/r/t</a>"));
    let attrs = with(
        "https://github.com/",
        opts,
        html().with_link_attribute("rel", "nofollow"),
    );
    assert!(attrs.contains("rel=\"nofollow\""));
    assert_eq!(
        rc("http://github.com/rtomayko/rdiscount"),
        "<p>http://github.com/rtomayko/rdiscount</p>\n"
    );
    assert_eq!(
        with(
            "http://github.com/rtomayko/rdiscount",
            Extensions::default().with_autolink(),
            html()
        ),
        "<p><a href=\"http://github.com/rtomayko/rdiscount\">http://github.com/rtomayko/rdiscount</a></p>\n"
    );
}

#[test]
fn footnotes_exact_shape() {
    let opts = Extensions::default().with_footnotes();
    let md = "This is a footnote.[^1]\n\n[^1]: It provides additional information.";
    let out = with(md, opts, html());
    assert_eq!(
        out,
        "<p>This is a footnote.<sup id=\"fnref1\"><a href=\"#fn1\">1</a></sup></p>\n\n<div class=\"footnotes\">\n<hr>\n<ol>\n\n<li id=\"fn1\">\n<p>It provides additional information.&nbsp;<a href=\"#fnref1\">&#8617;</a></p>\n</li>\n\n</ol>\n</div>\n"
    );
    assert_eq!(
        with(
            "Some text without a marker\n\n[^1] And a trailing definition",
            opts,
            html()
        ),
        "<p>Some text without a marker</p>\n\n<p>[^1] And a trailing definition</p>\n"
    );
    assert_eq!(
        with(
            "Some text with a marker[^1] but no definition.",
            opts,
            html()
        ),
        "<p>Some text with a marker[^1] but no definition.</p>\n"
    );
    let tick = "Here[^a`b] and `code`.\n\n[^a`b]: note";
    assert_eq!(
        with(tick, opts, html()),
        "<p>Here<sup id=\"fnref1\"><a href=\"#fn1\">1</a></sup> and <code>code</code>.</p>\n\n<div class=\"footnotes\">\n<hr>\n<ol>\n\n<li id=\"fn1\">\n<p>note&nbsp;<a href=\"#fnref1\">&#8617;</a></p>\n</li>\n\n</ol>\n</div>\n"
    );
}

#[test]
fn renderer_options_and_safe_mode() {
    assert!(!with(
        "![:dust mite](http://dust.mite/image.png) <img src=\"image.png\" />",
        Extensions::default(),
        html().with_no_images(true)
    )
    .contains("<img"));
    assert_eq!(
        with(
            "![alt](http://example.com/a.png)",
            Extensions::default(),
            html().with_no_links(true)
        ),
        "<p><img src=\"http://example.com/a.png\" alt=\"alt\"></p>\n"
    );
    assert!(!with(
        "[This link](http://example.net/) <a href=\"links.html\">links</a>",
        Extensions::default(),
        html().with_no_links(true)
    )
    .contains("<a "));
    assert_eq!(
        with(
            "[IRC](irc://chat.freenode.org/#freenode)",
            Extensions::default(),
            html().with_safe_links_only(true)
        ),
        "<p>[IRC](irc://chat.freenode.org/#freenode)</p>\n"
    );
    assert!(with(
        "[anchor](#anchor)",
        Extensions::default(),
        html().with_safe_links_only(true)
    )
    .contains("<a href=\"#anchor\">anchor</a>"));
    let hard = with(
        "Hello world,\nthis is just a simple test",
        Extensions::default(),
        html().with_hard_wrap(true),
    );
    assert!(hard.contains("<br>"));
    assert!(with(
        "\tclass Foo\nend",
        Extensions::default(),
        html().with_prettify(true)
    )
    .contains("<pre><code class=\"prettyprint\">"));
    assert!(
        with("`class`", Extensions::default(), html().with_prettify(true))
            .contains("<code class=\"prettyprint\">")
    );
    assert!(with(
        "~~~ruby\ncode\n~~~",
        Extensions::default().with_fenced_code_blocks(),
        html().with_prettify(true)
    )
    .contains("<code class=\"prettyprint lang-ruby\">"));
    assert!(with(
        "This is a [simple](http://test.com) test.",
        Extensions::default(),
        html().with_link_attribute("rel", "blank")
    )
    .contains("rel=\"blank\""));
    assert!(!with(
        "Hello <style> foo { bar: baz; } </style> !",
        Extensions::default(),
        html().with_no_styles(true)
    )
    .contains("<style>"));
    assert!(!with(
        "![foo](javascript:while(1);)",
        Extensions::default(),
        html().with_safe_links_only(true)
    )
    .contains("img src"));
    assert_eq!(
        with(
            "[a](http://x.com) ![b](http://x.com/b.png)",
            Extensions::default(),
            html().with_no_links(true).with_no_images(true)
        ),
        "<p>[a](http://x.com) ![b](http://x.com/b.png)</p>\n"
    );
    assert_eq!(
        with(
            "    x = 1",
            Extensions::default().with_disable_indented_code_blocks(),
            html()
        ),
        "<p>x = 1</p>\n"
    );
}

#[test]
fn toc_renderer_and_anchor_edges() {
    let md = "# A title\n## A __nice__ subtitle\n## Another one\n### A sub-sub-title\n### 見出し";
    let toc = toc_markdown(md, &Extensions::default(), &html(), 1, 6);
    assert!(toc.starts_with("<ul>"));
    assert!(toc.ends_with("</ul>\n"));
    assert_eq!(toc.matches("<ul>").count(), 3);
    assert_eq!(toc.matches("<li>").count(), 5);
    assert!(toc.contains("a-title"));
    assert!(toc.contains("a-nice-subtitle"));
    assert!(toc.contains("another-one"));
    assert!(toc.contains("A <strong>nice</strong> subtitle"));
    let limited = toc_markdown(md, &Extensions::default(), &html(), 1, 2);
    assert_eq!(limited.matches("<li>").count(), 3);
    assert!(!limited.contains("A sub-sub-title"));
    let escaped = toc_markdown(
        md,
        &Extensions::default(),
        &html().with_escape_html(true),
        1,
        6,
    );
    assert!(escaped.contains("&lt;strong&gt;"));
    assert!(!escaped.contains("<strong>"));
    let footnote_toc = toc_markdown(
        "# Title\n\nSee the note.[^1]\n\n[^1]: The note itself.",
        &Extensions::default().with_footnotes(),
        &html(),
        1,
        6,
    );
    assert!(footnote_toc.contains("title"));
    assert!(!footnote_toc.contains("footnotes"));
    assert!(!footnote_toc.contains("The note itself"));
}

#[test]
fn stripdown_renderer_cases() {
    let ext = Extensions::default();
    assert_eq!(strip_markdown("# Foo bar", &ext), "Foo bar\n");
    assert_eq!(
        strip_markdown("\tclass Foo\n\tend", &ext),
        "class Foo\nend\n"
    );
    let md = "Look at this ![picture](http://example.org/picture.png)\nAnd this: ![](http://example.org/image.jpg)";
    assert_eq!(
        strip_markdown(md, &ext),
        "Look at this picture http://example.org/picture.png\nAnd this: http://example.org/image.jpg\n"
    );
    assert_eq!(
        strip_markdown("Here's an [example](https://github.com)", &ext),
        "Here's an example (https://github.com)\n"
    );
    let table = "| Left-Aligned  | Centre Aligned  | Right Aligned |\n| :------------ |:---------------:| -----:|\n| col 3 is      | some wordy text | $1600 |\n| col 2 is      | centered        |   $12 |";
    assert_eq!(
        strip_markdown(table, &Extensions::default().with_tables()),
        "Left-Aligned\tCentre Aligned\tRight Aligned\t\ncol 3 is\tsome wordy text\t$1600\t\ncol 2 is\tcentered\t$12\t\n"
    );
    assert_eq!(
        strip_markdown("==Hello world!==", &Extensions::default().with_highlight()),
        "Hello world!\n"
    );
    assert_eq!(
        strip_markdown(
            "A common idiom is \"Hello world\"",
            &Extensions::default().with_quote()
        ),
        "A common idiom is Hello world\n"
    );
    assert_eq!(
        strip_markdown(
            "# H\n\n**bold** *em* [link](http://x.com) ![img](y.png)\n\n- a\n- b\n",
            &ext
        ),
        "H\nbold em link (http://x.com) img y.png\na\nb\n"
    );
    assert_eq!(strip_markdown("```\ncode\n```", &ext), "\ncode\n\n");
    let fenced = Extensions::default().with_fenced_code_blocks();
    assert_eq!(
        strip_markdown("```\n[x]: http://x\n```", &fenced),
        "[x]: http://x\n"
    );
    assert_eq!(
        strip_markdown("```\ncode\n``` trailing\n[x]: http://x\n", &fenced),
        "code\n``` trailing\n[x]: http://x\n"
    );
    assert_eq!(strip_markdown("para\n- item", &ext), "para\n- item\n");
    assert_eq!(
        strip_markdown("para\n- item", &Extensions::default().with_lax_spacing()),
        "para\nitem\n"
    );
    assert_eq!(strip_markdown("a\n    b", &ext), "a\n    b\n");
    assert_eq!(
        strip_markdown("para\n```\ncode\n```", &fenced),
        "para\n\ncode\n\n"
    );
    assert_eq!(
        strip_markdown("para\n```\ncode\n```", &fenced.with_lax_spacing()),
        "para\ncode\n"
    );
    assert_eq!(strip_markdown("> quote\n\nline", &ext), "quote\nline\n");
    assert_eq!(
        strip_markdown("Text with <b>html</b>", &ext),
        "Text with <b>html</b>\n"
    );
}

#[test]
fn bom_wildcard_emphasis_and_escaped_unicode_match_redcarpet() {
    assert_eq!(rc("\u{feff}# Title\n"), "<h1>Title</h1>\n");
    assert_eq!(rc("./x/**/*.json"), "<p>./x/*<em>/</em>.json</p>\n");
    assert_eq!(rc("**/*.json"), "<p>*<em>/</em>.json</p>\n");
    assert_eq!(rc("a**b"), "<p>a**b</p>\n");
    assert_eq!(rc("a**b**c"), "<p>a<strong>b</strong>c</p>\n");
    assert_eq!(rc("*\\é*"), "<p><em>\\é</em></p>\n");
    assert_eq!(
        with(
            "~~\\é~~",
            Extensions::default().with_strikethrough(),
            html()
        ),
        "<p><del>\\é</del></p>\n"
    );
}

#[test]
fn reference_links_and_extra_blocks() {
    let md = "This is [Google][1] and [Example][].\n\n[1]: https://google.com \"Google\"\n[Example]: https://example.com";
    let out = rc(md);
    assert!(out.contains("<a href=\"https://google.com\" title=\"Google\">Google</a>"));
    assert!(out.contains("<a href=\"https://example.com\">Example</a>"));
    let quote = rc(" > Isn't it wonderful just to be alive.");
    assert_eq!(
        quote,
        "<blockquote>\n<p>Isn&#39;t it wonderful just to be alive.</p>\n</blockquote>\n"
    );
    let fenced = "foo\n\n~~~\ncode\n~~~\n\nbar";
    assert_eq!(
        with(
            fenced,
            Extensions::default().with_fenced_code_blocks(),
            html()
        ),
        "<p>foo</p>\n\n<pre><code>code\n</code></pre>\n\n<p>bar</p>\n"
    );
    assert_eq!(rc("A\nB"), "<p>A\nB</p>\n");
    assert_eq!(rc("######\n#Body#\n######"), "<h1>Body</h1>\n");
    assert!(!with(
        "#123 a header yes\n",
        Extensions::default().with_space_after_headers(),
        html()
    )
    .contains("<h1>"));
    let ent = with(
        "https://github.com/rtomayko/tilt/issues?milestone=1&state=open",
        Extensions::default().with_autolink(),
        html(),
    );
    assert_eq!(
        ent,
        "<p><a href=\"https://github.com/rtomayko/tilt/issues?milestone=1&state=open\">https://github.com/rtomayko/tilt/issues?milestone=1&amp;state=open</a></p>\n"
    );
    let no_rewind = with(
        "_!dl_1@danlec.com",
        Extensions::default().with_autolink(),
        html(),
    );
    assert_eq!(
        no_rewind,
        "<p><em>!dl</em><a href=\"mailto:1@danlec.com\">1@danlec.com</a></p>\n"
    );
    let no_rewind2 = with(
        "abc123_www.foo.com_@foo.com",
        Extensions::default().with_autolink(),
        html(),
    );
    assert_eq!(
        no_rewind2,
        "<p>abc123<em><a href=\"http://www.foo.com\">www.foo.com</a></em>@foo.com</p>\n"
    );
    assert_eq!(
        rc("<http://example.com> <foo@bar.com>"),
        "<p><a href=\"http://example.com\">http://example.com</a> <a href=\"mailto:foo@bar.com\">foo@bar.com</a></p>\n"
    );
    assert_eq!(
        rc("foo <asdf-qwerty>bar</asdf-qwerty> and <a_b>baz</a_b>"),
        "<p>foo <asdf-qwerty>bar</asdf-qwerty> and <a_b>baz</a_b></p>\n"
    );
}

#[test]
fn html5_blocks_and_script_tags() {
    let details = "<details>\n  log:\n\n</details>";
    assert_eq!(rc(details), format!("{details}\n"));
    let section = "<section>\n  <p>The quick brown fox jumps over the lazy dog.</p>\n</section>";
    assert_eq!(rc(section), format!("{section}\n"));
    let figure = "<figure>\n  <img src=\"http://example.org/image.jpg\" alt=\"\">\n  <figcaption>\n    <p>Hello world!</p>\n  </figcaption>\n</figure>";
    assert_eq!(rc(figure), format!("{figure}\n"));
    let script = "<script type=\"text/javascript\">\n  alert('Foo!');\n</script>";
    assert_eq!(rc(script), format!("{script}\n"));
    let section_code =
        "\t<section>\n\t\t<p>The quick brown fox jumps over the lazy dog.</p>\n\t</section>";
    assert_eq!(
        rc(section_code),
        "<pre><code>&lt;section&gt;\n    &lt;p&gt;The quick brown fox jumps over the lazy dog.&lt;/p&gt;\n&lt;/section&gt;\n</code></pre>\n"
    );
}
