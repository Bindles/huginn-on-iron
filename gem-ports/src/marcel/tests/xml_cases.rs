use super::super::{mime_type_for, xml as xml_refine, DEFAULT_MIME};

const DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>";

fn detect(data: &[u8]) -> String {
    mime_type_for(Some(data), None, None, None)
}

fn xml(body: &str) -> Vec<u8> {
    format!("{DECLARATION}\n{body}").into_bytes()
}

fn xml11(body: &str) -> Vec<u8> {
    format!("<?xml version=\"1.1\"?>\n{body}").into_bytes()
}

fn xliff_type() -> String {
    let document = xml("<xliff xmlns=\"urn:oasis:names:tc:xliff:document:1.2\" version=\"1.2\"/>");
    detect(&document)
}

fn utf16le_with_bom(text: &str) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

fn utf16be_with_bom(text: &str) -> Vec<u8> {
    let mut out = vec![0xFE, 0xFF];
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_be_bytes());
    }
    out
}

#[test]
fn refined_xml_vocabularies_are_recognized() {
    assert_eq!(
        detect(&xml(
            "<rss version=\"2.0\"><channel><title>t</title></channel></rss>"
        )),
        "application/rss+xml"
    );
    assert_eq!(
        detect(&xml(
            "<feed xmlns=\"http://www.w3.org/2005/Atom\"><title>t</title></feed>"
        )),
        "application/atom+xml"
    );
    assert_eq!(
        detect(&xml(
            "<feed xmlns=\"http://purl.org/atom/ns#\" version=\"0.3\"><title>t</title></feed>"
        )),
        "application/atom+xml"
    );
    assert_eq!(
        detect(&xml("<kml><Placemark/></kml>")),
        "application/vnd.google-earth.kml+xml"
    );
    for namespace in [
        "http://www.opengis.net/kml/2.2",
        "http://earth.google.com/kml/2.0",
        "http://earth.google.com/kml/2.1",
        "http://earth.google.com/kml/2.2",
    ] {
        assert_eq!(
            detect(&xml(&format!(
                "<kml xmlns=\"{namespace}\"><Placemark/></kml>"
            ))),
            "application/vnd.google-earth.kml+xml"
        );
    }
    assert_eq!(
        detect(&xml(
            "<k:kml xmlns:k=\"http://www.opengis.net/kml/2.2\"><k:Placemark/></k:kml>"
        )),
        "application/vnd.google-earth.kml+xml"
    );
    assert_eq!(
        detect(&xml(
            "<h:html xmlns:h=\"http://www.w3.org/1999/xhtml\"><h:body/></h:html>"
        )),
        "application/xhtml+xml"
    );
    let plist = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict><key>Name</key><string>Marcel</string></dict>\n</plist>\n";
    assert_eq!(detect(plist.as_bytes()), "application/x-plist");
    assert_eq!(
        detect(&xml(
            "<xsl:stylesheet version=\"1.0\" xmlns:xsl=\"http://www.w3.org/1999/XSL/Transform\"/>"
        )),
        "application/xslt+xml"
    );
    assert_eq!(
        detect(&xml(
            "<ONIXMessage xmlns=\"http://ns.editeur.org/onix/3.0/reference\" release=\"3.0\"/>"
        )),
        "application/onix-message+xml"
    );
    assert_eq!(
        detect(&xml("<ONIXMessage release=\"3.0\"/>")),
        "application/onix-message+xml"
    );
    assert_eq!(
        detect(&xml(
            "<sl:document xmlns:sl=\"http://developer.apple.com/namespaces/sl\"/>"
        )),
        "application/vnd.apple.pages"
    );
    assert_eq!(
        detect(&xml(
            "<ls:document xmlns:ls=\"http://developer.apple.com/namespaces/ls\"/>"
        )),
        "application/vnd.apple.numbers"
    );
    assert_eq!(
        detect(&xml(
            "<key:presentation xmlns:key=\"http://developer.apple.com/namespaces/keynote2\"/>"
        )),
        "application/vnd.apple.keynote"
    );
    assert_eq!(
        detect(&xml(
            "<?mso-application progid=\"Word.Document\"?>\n<w:wordDocument xmlns:w=\"http://schemas.microsoft.com/office/word/2003/wordml\"><w:body/></w:wordDocument>"
        )),
        "application/vnd.ms-wordml"
    );
    assert_eq!(
        detect(&xml(
            "<?mso-application progid=\"Excel.Sheet\"?>\n<Workbook xmlns=\"urn:schemas-microsoft-com:office:spreadsheet\"><Worksheet/></Workbook>"
        )),
        "application/vnd.ms-spreadsheetml"
    );
    assert_eq!(xliff_type(), "application/xliff+xml");
}

#[test]
fn root_xml_refinement_handles_fragments_and_unknown_roots() {
    for root in [
        "body", "p", "script", "frameset", "iframe", "link", "BODY", "P", "SCRIPT",
    ] {
        let document = xml(&format!("<{root}>x</{root}>"));
        assert_eq!(detect(&document), "text/html", "{root}");
    }
    assert_eq!(
        detect(&xml("<manifest xmlns=\"urn:example:manifest\"/>")),
        "application/xml"
    );
    assert_eq!(
        detect(&xml("<rss xmlns=\"urn:example:not-rss\" version=\"2.0\"/>")),
        "application/xml"
    );
    assert_eq!(
        detect(&xml("<body xmlns=\"urn:example:not-html\"/>")),
        "application/xml"
    );
    assert_eq!(
        detect(b"<rss version=\"2.0\"><channel/></rss>"),
        DEFAULT_MIME
    );
    assert_eq!(
        detect(b"<!-- generated by a feed builder -->\n<rss version=\"2.0\"><channel/></rss>"),
        "application/rss+xml"
    );
    assert_eq!(
        detect(
            xml("<!-- one -->\n<!-- two\n spans lines -->\n<feed xmlns=\"http://www.w3.org/2005/Atom\"/>")
                .as_slice()
        ),
        "application/atom+xml"
    );
}

#[test]
fn prolog_doctype_and_attribute_parsing_match_sax() {
    let dtd = xml(
        "<!DOCTYPE rss [\n  <!ENTITY brand \"<b>Acme</b>\">\n  <!ENTITY quote '\"quoted\"'>\n  <!-- don't stop here > -->\n  <?pi with > inside?>\n  <!ELEMENT rss (channel)>\n]>\n<rss version=\"2.0\"><channel><title>&brand;</title></channel></rss>",
    );
    assert_eq!(detect(&dtd), "application/rss+xml");
    assert_eq!(
        detect(&xml("<rss version=\"2.0\" note=\"a > b\"><channel/></rss>")),
        "application/rss+xml"
    );
    assert_eq!(
        detect(&xml(
            "<kml note='x > y' xmlns=\"http://www.opengis.net/kml/2.2\"/>"
        )),
        "application/vnd.google-earth.kml+xml"
    );
    assert_eq!(
        detect(&xml(
            "<feed\n    xml:lang=\"en\"\n\ttítulo=\"x\"\n    xmlns=\"http://www.w3.org/2005/Atom\"\n>\n</feed>"
        )),
        "application/atom+xml"
    );
    assert_eq!(
        detect(&xml("<rss xmlns=\"\" version=\"2.0\"/>")),
        "application/rss+xml"
    );
}

#[test]
fn byte_order_marks_and_utf16_truncation_work() {
    let mut utf8 = b"\xEF\xBB\xBF".to_vec();
    utf8.extend_from_slice(&xml("<rss version=\"2.0\"/>"));
    assert_eq!(detect(&utf8), "application/rss+xml");
    let le = utf16le_with_bom(&format!("{DECLARATION}\n<rss version=\"2.0\"/>"));
    assert_eq!(detect(&le), "application/rss+xml");
    let be = utf16be_with_bom(&format!(
        "{DECLARATION}\n<feed xmlns=\"http://www.w3.org/2005/Atom\"/>"
    ));
    assert_eq!(detect(&be), "application/atom+xml");

    let document_text =
        format!("{DECLARATION}\n<rss version=\"2.0\"><channel><title>feed</title></channel></rss>");
    let document = utf16le_with_bom(&document_text);
    let root_start = document
        .windows(8)
        .position(|window| window == b"<\0r\0s\0s\0")
        .unwrap();
    let root_end = document[root_start..]
        .windows(2)
        .position(|window| window == b">\0")
        .unwrap()
        + root_start
        + 2;
    assert_eq!(
        detect(&document[..(root_end + 7).min(document.len())]),
        "application/rss+xml"
    );
    assert_eq!(detect(&document[..root_end - 3]), "application/xml");
}

#[test]
fn scan_limit_truncation_and_adversarial_prologs_fail_safely() {
    let declaration_len = DECLARATION.len();
    let prolog = format!(
        "{DECLARATION}<!--{}-->",
        "x".repeat(64 * 1024 - declaration_len - 20)
    );
    let document = format!("{prolog}<rss version=\"2.0\"><channel/></rss>");
    assert_eq!(detect(document.as_bytes()), "application/xml");
    let distant = format!(
        "{DECLARATION}<!--{}--><rss version=\"2.0\"/>",
        "x".repeat(64 * 1024)
    );
    assert_eq!(detect(distant.as_bytes()), "application/xml");
    let large = format!("{DECLARATION}<!--{}--><rss/>", "x".repeat(10 * 1024 * 1024));
    assert_eq!(detect(large.as_bytes()), "application/xml");
    let quotes = format!("{DECLARATION}\n<!DOCTYPE r [{}", "\"".repeat(20_000));
    let mut adversarial = quotes.into_bytes();
    for _ in 0..5_000 {
        adversarial.extend_from_slice(b"<!--");
    }
    assert_eq!(detect(&adversarial), "application/xml");
    let pis = format!(
        "{DECLARATION}\n{}<!DOCTYPE r [{}",
        "<?a?>".repeat(10_000),
        "<?b ]>".repeat(5_000)
    );
    assert_eq!(detect(pis.as_bytes()), "application/xml");
}

#[test]
fn malformed_prologs_and_unsupported_semantics_stay_generic() {
    for document in [
        DECLARATION.to_string(),
        format!("{DECLARATION}\ngarbage <rss version=\"2.0\"/>"),
        format!("{DECLARATION}\n<!-- unterminated <rss version=\"2.0\"/>"),
        format!("{DECLARATION}\n<!DOCTYPE rss [ <!ENTITY x \"unterminated> ]><rss/>"),
        format!("{DECLARATION}\n<rss version=\"2.0\" <channel/></rss>"),
        format!("{DECLARATION}\n<k:kml><k:Placemark/></k:kml>"),
    ] {
        assert_eq!(detect(document.as_bytes()), "application/xml", "{document}");
    }
    assert_eq!(
        detect(&xml("<feed xmlns=\"http://www.w3.org/2005/&#65;tom\"/>")),
        "application/xml"
    );
    assert_eq!(
        detect(&xml(
            "<!DOCTYPE feed [<!ATTLIST feed xmlns CDATA #FIXED \"http://www.w3.org/2005/Atom\">]><feed/>"
        )),
        "application/xml"
    );
    assert_eq!(
        detect(&xml("<feed xmlns=\"http://www.w3.org/2005/\nAtom\"/>")),
        "application/xml"
    );
}

#[test]
fn encoding_validation_and_legacy_decoders_work() {
    let latin_bytes = b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><!-- caf\xE9 --><rss/>";
    assert_eq!(detect(latin_bytes), "application/rss+xml");

    let sjis_cases: &[&[u8]] = &[
        b"<?xml version=\"1.0\" encoding=\"Shift_JIS\"?><rss \x83\x5c=\"1\"/>",
        b"<?xml version=\"1.0\" encoding=\"Shift_JIS\"?><rss note=\"\x83\x5c\"/>",
        b"<?xml version=\"1.0\" encoding=\"Shift_JIS\"?><!DOCTYPE rss [<!-- \x81\x5d -->]><rss/>",
        b"<?xml version=\"1.0\" encoding=\"Shift_JIS\"?><!-- \x83\x5c --><rss/>",
        b"<?xml version=\"1.0\" encoding=\"Shift_JIS\"?><!-- \x82\xa0 --><rss/>",
    ];
    for document in sjis_cases {
        assert_eq!(detect(document), "application/rss+xml");
    }
    assert_eq!(
        detect(b"<?xml version=\"1.0\" encoding=\"Shift_JIS\"?><rss note=\"\x82\"/>"),
        "application/xml"
    );
    assert_eq!(
        detect(b"<?xml version=\"1.0\" encoding=\"Shift_JIS\"?><rss/>\x82"),
        "application/rss+xml"
    );
    let mut split_sjis = b"<?xml version=\"1.0\" encoding=\"Shift_JIS\"?><rss/>".to_vec();
    split_sjis.resize(64 * 1024 - 1, b'x');
    split_sjis.extend_from_slice(&[0x83, 0x5C]);
    assert_eq!(detect(&split_sjis), "application/rss+xml");

    assert_eq!(
        detect(b"<?xml version=\"1.0\" encoding=\"US-ASCII\"?><rss/>"),
        "application/rss+xml"
    );
    assert_eq!(
        detect(b"<?xml version=\"1.0\" encoding=\"US-ASCII\"?><!-- caf\xE9 --><rss/>"),
        "application/xml"
    );
    assert_eq!(
        detect(b"<?xml version=\"1.0\" encoding=\"US-ASCII\"?><rss/>\xE9"),
        "application/rss+xml"
    );
    assert_eq!(
        detect(b"<?xml version=\"1.0\" encoding=\"utf-8\"?><!-- caf\xC3\xA9 --><rss/>"),
        "application/rss+xml"
    );
    for encoding in ["x-unknown", "locale", "UTF-16"] {
        let document = format!("<?xml version=\"1.0\" encoding=\"{encoding}\"?><rss/>");
        assert_eq!(detect(document.as_bytes()), "application/xml", "{encoding}");
    }

    let mut invalid_utf8 = format!("{DECLARATION}\n<!-- ").into_bytes();
    invalid_utf8.push(0xFF);
    invalid_utf8.extend_from_slice(b" --><rss version=\"2.0\"/>");
    assert_eq!(detect(&invalid_utf8), "application/xml");
    let mut invalid_attr = format!("{DECLARATION}\n<rss version=\"2.0\" note=\"").into_bytes();
    invalid_attr.push(0xFF);
    invalid_attr.extend_from_slice(b"\"/>");
    assert_eq!(detect(&invalid_attr), "application/xml");
    let mut invalid_after_root = format!("{DECLARATION}\n<rss version=\"2.0\">").into_bytes();
    invalid_after_root.extend_from_slice(b"<!-- ");
    invalid_after_root.push(0xFF);
    invalid_after_root.extend_from_slice(b" --></rss>");
    assert_eq!(detect(&invalid_after_root), "application/rss+xml");

    let mut lone_surrogate = utf16le_with_bom(&format!("{DECLARATION}\n<!-- X --><rss/>"));
    let marker = lone_surrogate
        .windows(2)
        .position(|window| window == b"X\0")
        .unwrap();
    lone_surrogate[marker] = 0x00;
    lone_surrogate[marker + 1] = 0xD8;
    assert_eq!(detect(&lone_surrogate), "application/xml");

    let split_pair = {
        let mut bytes = utf16le_with_bom(&format!("{DECLARATION}\n<rss/>\u{1F600}"));
        let len = bytes.len();
        bytes.truncate(len - 2);
        bytes
    };
    assert_eq!(detect(&split_pair), "application/rss+xml");
}

#[test]
fn prolog_declaration_pi_comment_and_namespace_rules_match_sax() {
    for document in [
        format!("{DECLARATION}\n<?XML version=\"1.0\"?><rss/>"),
        format!("{DECLARATION}\n<?xml encoding=\"UTF-8\"?><rss/>"),
        format!("{DECLARATION}\n<?xml version=\"1.0\"?><?xml version=\"1.0\"?><rss/>"),
        format!("<!-- first -->{DECLARATION}\n<rss/>"),
        format!("{DECLARATION}\n<!-- a -- b --><rss/>"),
        format!("{DECLARATION}\n<!-- ends with hyphen ---><rss/>"),
        format!("{DECLARATION}\n<!DOCTYPE rss [ <!-- a -- b --> ]><rss/>"),
        format!("{DECLARATION}\n<?xml version=\"1.0\" garbage?><rss/>"),
        format!("{DECLARATION}\n<?xml version=\"1.0\"garbage?><rss/>"),
        format!("{DECLARATION}\n<?xml version=\"1.0\" standalone=\"maybe\"?><rss/>"),
        format!("{DECLARATION}\n<?xml version=\"1.0\" encoding=\"UTF-8\" encoding=\"Shift_JIS\"?><rss/>"),
        format!("{DECLARATION}\n<?xml version=\"1.0\" standalone=\"no\" encoding=\"UTF-8\"?><rss/>"),
        "<?xml version=\"1.9\"?><rss/>".to_string(),
    ] {
        assert_eq!(detect(document.as_bytes()), "application/xml", "{document}");
    }
    for document in [
        format!("{DECLARATION}\n<?XmL-ish only the exact xml target is reserved?><rss/>"),
        format!("{DECLARATION}\n<?xml-stylesheet href=\"s.xsl\"?><rss/>"),
        "<?xml version=\"1.0\" standalone=\"yes\"?><rss/>".to_string(),
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"no\"?><rss/>".to_string(),
        "<?xml version = \"1.0\" ?>\n<rss/>".to_string(),
        format!("{DECLARATION}\n<?pi?><rss/>"),
        format!("{DECLARATION}\n<?pi data?><rss/>"),
        format!("{DECLARATION}\n<?p:x?><rss/>"),
        format!("{DECLARATION}\n<?café-pi ?><rss/>"),
        "<?xml version=\"1.1\"?><rss/>".to_string(),
    ] {
        assert_eq!(
            detect(document.as_bytes()),
            "application/rss+xml",
            "{document}"
        );
    }
    assert_eq!(detect(&xml("<?pi?x?><rss/>")), "application/xml");

    for document in [
        xml("<rss xmlns=\"urn:not-rss\" xmlns=\"\" version=\"2.0\"/>"),
        xml("<feed xmlns=\"http://www.w3.org/2005/Atom\" xmlns=\"http://www.w3.org/2005/Atom\"/>"),
        xml("<k:kml xmlns:k=\"http://www.opengis.net/kml/2.2\" xmlns:k=\"http://www.opengis.net/kml/2.2\"/>"),
        xml("<rss xmlns:a=\"urn:x\" xmlns:b=\"urn:x\" a:x=\"1\" b:x=\"2\"/>"),
        xml("<rss p:x=\"1\"/>"),
        xml("<rss a:b:c=\"1\"/>"),
        xml("<rss note=\"a<b\"/>"),
        xml("<rss xmlns:xml=\"urn:x\"/>"),
        xml("<rss xmlns:xmlns=\"urn:x\"/>"),
        xml("<rss xmlns:a=\"http://www.w3.org/XML/1998/namespace\"/>"),
        xml("<rss xmlns=\"http://www.w3.org/2000/xmlns/\"/>"),
        xml("<rss xmlns:a=\"\"/>"),
        xml("<rss note=\"a&b\"/>"),
        xml("<rss note=\"a&#xZZ;b\"/>"),
        xml("<rss xmlns:·p=\"urn:x\"/>"),
        xml("<·rss/>"),
        xml("<?·pi ?><rss/>"),
        xml("<rss note=\"&·e;\"/>"),
        xml("<rss note=\"&nbsp;\"/>"),
        xml("<rss note=\"&#1;\"/>"),
        xml("<rss note=\"&#xD800;\"/>"),
        xml("<rss note=\"&#x110000;\"/>"),
        xml("<rss note=\"&#xFFFE;\"/>"),
        xml("<rss note=\"&#00000001;\"/>"),
        xml("<rss note=\"&#00000000;\"/>"),
        xml("<rss note=\"&#000000000000001114112;\"/>"),
        xml("<rss note=\"&#99999999999999999999;\"/>"),
        xml("<rss note=\"&#x00110000;\"/>"),
        xml("<rss xmlns:p=\"\"/>"),
        xml11("<p:rss xmlns:p=\"\"/>"),
        xml11("<rss xmlns:xml=\"\"/>"),
        xml11("<rss note=\"&#0;\"/>"),
        xml11("<rss note=\"&#x0000;\"/>"),
    ] {
        assert_eq!(detect(&document), "application/xml", "{:?}", String::from_utf8_lossy(&document));
    }
    for document in [
        xml("<rss xmlns:a=\"urn:x\" xmlns:b=\"urn:y\" a:x=\"1\" b:x=\"2\"/>"),
        xml("<rss xml:lang=\"en\" version=\"2.0\"/>"),
        xml("<rss xmlns:xml=\"http://www.w3.org/XML/1998/namespace\"/>"),
        xml("<rss note=\"a&amp;b\"/>"),
        xml("<rss note=\"&#65;&#x41;\"/>"),
        xml("<rss café=\"1\"/>"),
        xml("<rss note=\"&quot;&apos;&lt;&gt;&amp;\"/>"),
        xml("<!DOCTYPE rss [<!ENTITY nbsp \"&#xA0;\">]>\n<rss note=\"&nbsp;\"/>"),
        xml("<!DOCTYPE rss [<!ENTITY p:x \"y\">]>\n<rss note=\"&p:x;\"/>"),
        xml("<rss note=\"&#00000009;\"/>"),
        xml("<rss note=\"&#x000000041;\"/>"),
        xml11("<rss xmlns:p=\"\"/>"),
        xml11("<rss note=\"&#1;\"/>"),
        xml("<rss note=\"&#x10FFFF;\"/>"),
        format!("{DECLARATION}\n<!-- \u{0080} --><rss/>").into_bytes(),
        format!("{DECLARATION}\n<!-- a < b --><rss/>").into_bytes(),
    ] {
        assert_eq!(
            detect(&document),
            "application/rss+xml",
            "{:?}",
            String::from_utf8_lossy(&document)
        );
    }
    for forbidden in [
        "<!-- \u{0000} --><rss/>",
        "<rss note=\"a\u{0001}b\"/>",
        "<!-- \u{0001} --><rss/>",
    ] {
        assert_eq!(detect(&xml(forbidden)), "application/xml", "{forbidden:?}");
    }
    for document in [
        "<?xml version=\"1.1\"?><!-- \u{0001} --><rss/>",
        "<?xml version=\"1.1\"?><!-- \u{0080} --><rss/>",
    ] {
        assert_eq!(
            detect(document.as_bytes()),
            "application/xml",
            "{document:?}"
        );
    }
}

#[test]
fn xml_refinement_only_applies_to_generic_xml_and_helpers_work() {
    let data = xml("<rss/>");
    assert_eq!(
        xml_refine::refine_bytes(&data, "application/zip"),
        "application/zip"
    );
    assert_eq!(xml_refine::refine_bytes(&data, "text/html"), "text/html");
    assert_eq!(
        xml_refine::refine_bytes(&data, "application/xml"),
        "application/rss+xml"
    );
    assert_eq!(detect(b""), DEFAULT_MIME);
    assert_eq!(detect(b"   \n"), DEFAULT_MIME);
    assert_eq!(
        mime_type_for(Some(&xml("<root/>")), Some("feed.rss"), None, None),
        "application/rss+xml"
    );
    assert_eq!(
        mime_type_for(Some(&xml("<root/>")), Some("feed.atom"), None, None),
        "application/atom+xml"
    );
    assert_eq!(
        mime_type_for(
            Some(&xml("<root/>")),
            None,
            None,
            Some("application/xslt+xml")
        ),
        "application/xslt+xml"
    );
    assert_eq!(
        mime_type_for(
            Some(&xml("<rss version=\"2.0\"/>")),
            Some("feed.atom"),
            None,
            None
        ),
        "application/rss+xml"
    );
    assert_eq!(
        mime_type_for(
            Some(&xml("<rss version=\"2.0\"/>")),
            Some("feed.xml"),
            None,
            None
        ),
        "application/rss+xml"
    );
}
