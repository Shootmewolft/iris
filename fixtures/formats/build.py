import pathlib
import struct
import zipfile
import zlib

HERE = pathlib.Path(__file__).resolve().parent
STAMP = (2026, 1, 1, 0, 0, 0)


def png_chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


PIXEL_PNG = (
    b"\x89PNG\r\n\x1a\n"
    + png_chunk(b"IHDR", struct.pack(">IIBBBBB", 1, 1, 8, 2, 0, 0, 0))
    + png_chunk(b"IDAT", zlib.compress(b"\x00\x2a\x6f\xa8"))
    + png_chunk(b"IEND", b"")
)


def write_zip(name, entries):
    target = HERE / name
    with zipfile.ZipFile(target, "w") as archive:
        for entry_name, data, compressed in entries:
            info = zipfile.ZipInfo(entry_name, STAMP)
            info.compress_type = zipfile.ZIP_DEFLATED if compressed else zipfile.ZIP_STORED
            payload = data.encode("utf-8") if isinstance(data, str) else data
            archive.writestr(info, payload)


W_NS = (
    'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" '
    'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" '
    'xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math" '
    'xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" '
    'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
    'xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"'
)


def styled(style, body):
    return f'<w:p><w:pPr><w:pStyle w:val="{style}"/></w:pPr>{body}</w:p>'


def run(text, bold=False):
    props = "<w:rPr><w:b/></w:rPr>" if bold else ""
    return f'<w:r>{props}<w:t xml:space="preserve">{text}</w:t></w:r>'


def list_item(text):
    return (
        '<w:p><w:pPr><w:pStyle w:val="ListParagraph"/>'
        '<w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr></w:pPr>'
        f"{run(text)}</w:p>"
    )


def cell(text):
    return f'<w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/></w:tcPr><w:p>{run(text)}</w:p></w:tc>'


DRAWING = (
    '<w:r><w:drawing><wp:inline><wp:extent cx="95250" cy="95250"/><wp:docPr id="1" name="Pixel"/>'
    '<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture">'
    '<pic:pic><pic:nvPicPr><pic:cNvPr id="1" name="pixel.png"/><pic:cNvPicPr/></pic:nvPicPr>'
    '<pic:blipFill><a:blip r:embed="rIdImage"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>'
    '<pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="95250" cy="95250"/></a:xfrm>'
    '<a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic>'
    "</a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"
)

DOCX_BODY = "".join(
    [
        styled("Heading1", run("Tidal Gardens")),
        "<w:p>"
        + run("Salt marsh plants ")
        + run("grow where", bold=True)
        + run(" the sea visits twice a day.")
        + "</w:p>",
        "<w:p>" + run("Each ") + run("spr", bold=True) + run("ing", bold=True) + run(" the beds flood a little higher.") + "</w:p>",
        styled("Heading2", run("What to plant")),
        list_item("Sea lavender for colour."),
        list_item("Glasswort for the shallow beds."),
        list_item("Cordgrass along the outer edge."),
        '<w:tbl><w:tblPr><w:tblW w:w="4000" w:type="dxa"/></w:tblPr>'
        '<w:tblGrid><w:gridCol w:w="2000"/><w:gridCol w:w="2000"/></w:tblGrid>'
        '<w:tr><w:trPr><w:tblHeader/></w:trPr>' + cell("Plant") + cell("Salt tolerance") + "</w:tr>"
        "<w:tr>" + cell("Glasswort") + cell("High") + "</w:tr>"
        "<w:tr>" + cell("Sea lavender") + cell("Medium") + "</w:tr></w:tbl>",
        styled("Caption", run("Table 1. Salt tolerance by species.")),
        styled("Quote", run("The tide is a patient gardener.")),
        styled("SourceCode", run("water_level = read_gauge()")),
        "<w:p><m:oMathPara><m:oMath><m:r><m:t>h = 2t + 1</m:t></m:r></m:oMath></m:oMathPara></w:p>",
        "<w:p/>",
        "<w:p>" + run("A marker shows the high water line. ") + DRAWING + "</w:p>",
        "<w:p>" + run("Visit at low tide to see the roots.") + "</w:p>",
        '<w:sectPr><w:pgSz w:w="11906" w:h="16838"/></w:sectPr>',
    ]
)

DOCX_STYLES = (
    '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
    f"<w:styles {W_NS}>"
    '<w:docDefaults><w:rPrDefault><w:rPr><w:lang w:val="en-US"/></w:rPr></w:rPrDefault></w:docDefaults>'
    '<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/></w:style>'
    '<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/>'
    '<w:pPr><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:b/><w:sz w:val="32"/></w:rPr></w:style>'
    '<w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:basedOn w:val="Normal"/>'
    '<w:pPr><w:outlineLvl w:val="1"/></w:pPr><w:rPr><w:b/></w:rPr></w:style>'
    '<w:style w:type="paragraph" w:styleId="ListParagraph"><w:name w:val="List Paragraph"/><w:basedOn w:val="Normal"/></w:style>'
    '<w:style w:type="paragraph" w:styleId="Caption"><w:name w:val="caption"/><w:basedOn w:val="Normal"/></w:style>'
    '<w:style w:type="paragraph" w:styleId="Quote"><w:name w:val="Quote"/><w:basedOn w:val="Normal"/>'
    '<w:rPr><w:i/></w:rPr></w:style>'
    '<w:style w:type="paragraph" w:styleId="SourceCode"><w:name w:val="Source Code"/><w:basedOn w:val="Normal"/>'
    '<w:rPr><w:rFonts w:ascii="Courier New" w:hAnsi="Courier New"/></w:rPr></w:style>'
    "</w:styles>"
)

DOCX_NUMBERING = (
    '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
    f"<w:numbering {W_NS}>"
    '<w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/>'
    '<w:lvlText w:val="-"/></w:lvl></w:abstractNum>'
    '<w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num>'
    "</w:numbering>"
)


def build_docx():
    write_zip(
        "sample.docx",
        [
            (
                "[Content_Types].xml",
                '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
                '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
                '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
                '<Default Extension="xml" ContentType="application/xml"/>'
                '<Default Extension="png" ContentType="image/png"/>'
                '<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>'
                '<Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>'
                '<Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/>'
                '<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>'
                "</Types>",
                True,
            ),
            (
                "_rels/.rels",
                '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
                '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
                '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>'
                '<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>'
                "</Relationships>",
                True,
            ),
            (
                "docProps/core.xml",
                '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
                '<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" '
                'xmlns:dc="http://purl.org/dc/elements/1.1/">'
                "<dc:title>Field Notes on Tidal Gardens</dc:title><dc:language>en-US</dc:language>"
                "</cp:coreProperties>",
                True,
            ),
            (
                "word/_rels/document.xml.rels",
                '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
                '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
                '<Relationship Id="rIdStyles" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>'
                '<Relationship Id="rIdNumbering" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering" Target="numbering.xml"/>'
                '<Relationship Id="rIdImage" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/pixel.png"/>'
                "</Relationships>",
                True,
            ),
            (
                "word/document.xml",
                '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
                f"<w:document {W_NS}><w:body>{DOCX_BODY}</w:body></w:document>",
                True,
            ),
            ("word/styles.xml", DOCX_STYLES, True),
            ("word/numbering.xml", DOCX_NUMBERING, True),
            ("word/media/pixel.png", PIXEL_PNG, False),
        ],
    )


XHTML_HEAD = (
    '<?xml version="1.0" encoding="UTF-8"?>\n'
    '<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" lang="en" xml:lang="en">'
)

CHAPTER_ONE = (
    XHTML_HEAD
    + "<head><title>Arrival</title><link rel=\"stylesheet\" href=\"style.css\"/></head><body>"
    "<h1>Arrival</h1>"
    "<p>The keeper climbed the <em>ninety</em> steps before dawn.</p>"
    "<p>Fog &amp; salt covered the lamp room windows.</p>"
    "<ul><li>Trim the wick.</li><li>Polish the lens.</li></ul>"
    "<blockquote><p>Light is a promise kept every night.</p></blockquote>"
    '<figure><img src="pixel.png" alt="A tiny lamp"/><figcaption>The lamp at rest.</figcaption></figure>'
    "</body></html>"
)

CHAPTER_TWO = (
    XHTML_HEAD
    + "<head><title>Storm</title><script>document.write('hidden');</script></head><body>"
    "<section><h2>Storm</h2>"
    "<p>Waves reached the gallery rail by midnight.<a epub:type=\"noteref\" href=\"#n1\">1</a></p>"
    "<pre><code>log.append(\"wind 9\")</code></pre>"
    "<table><thead><tr><th>Hour</th><th>Wind</th></tr></thead>"
    "<tbody><tr><td>Midnight</td><td>Gale</td></tr></tbody></table>"
    "<div>The barometer kept falling.</div>"
    '<aside epub:type="footnote" id="n1"><p>Recorded in the old logbook.</p></aside>'
    "</section></body></html>"
)

NAV = (
    XHTML_HEAD
    + "<head><title>Contents</title></head><body><nav epub:type=\"toc\"><ol>"
    '<li><a href="ch1.xhtml">Arrival</a></li><li><a href="ch2.xhtml">Storm</a></li>'
    "</ol></nav></body></html>"
)

OPF = (
    '<?xml version="1.0" encoding="UTF-8"?>'
    '<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">'
    '<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">'
    '<dc:identifier id="uid">urn:uuid:7d1c2f3e-0000-4000-8000-000000000001</dc:identifier>'
    "<dc:title>A Lighthouse Logbook</dc:title><dc:language>en</dc:language>"
    '<meta property="dcterms:modified">2026-01-01T00:00:00Z</meta>'
    "</metadata><manifest>"
    '<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>'
    '<item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>'
    '<item id="ch2" href="ch2.xhtml" media-type="application/xhtml+xml" properties="scripted"/>'
    '<item id="css" href="style.css" media-type="text/css"/>'
    '<item id="img" href="pixel.png" media-type="image/png"/>'
    '</manifest><spine><itemref idref="ch1"/><itemref idref="ch2"/></spine></package>'
)


def build_epub():
    write_zip(
        "sample.epub",
        [
            ("mimetype", "application/epub+zip", False),
            (
                "META-INF/container.xml",
                '<?xml version="1.0" encoding="UTF-8"?>'
                '<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">'
                '<rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>'
                "</rootfiles></container>",
                True,
            ),
            ("OEBPS/content.opf", OPF, True),
            ("OEBPS/nav.xhtml", NAV, True),
            ("OEBPS/ch1.xhtml", CHAPTER_ONE, True),
            ("OEBPS/ch2.xhtml", CHAPTER_TWO, True),
            ("OEBPS/style.css", "body { font-family: serif; }\n", True),
            ("OEBPS/pixel.png", PIXEL_PNG, False),
        ],
    )


ODF_NS = (
    'xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" '
    'xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" '
    'xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" '
    'xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" '
    'xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" '
    'xmlns:dc="http://purl.org/dc/elements/1.1/" '
    'xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" office:version="1.3"'
)

ODT_CONTENT = (
    '<?xml version="1.0" encoding="UTF-8"?>'
    f"<office:document-content {ODF_NS}>"
    '<office:automatic-styles><style:style style:name="T1" style:family="text">'
    '<style:text-properties fo:font-weight="bold"/></style:style></office:automatic-styles>'
    "<office:body><office:text>"
    '<text:h text:outline-level="1">Orchard Ledger</text:h>'
    "<text:p>Apple trees need <text:span text:style-name=\"T1\">cold</text:span>"
    "<text:span text:style-name=\"T1\"> winters</text:span> to fruit well.</text:p>"
    "<text:p>Prune in late winter,<text:s/>before buds swell."
    '<text:note text:note-class="footnote"><text:note-citation>1</text:note-citation>'
    "<text:note-body><text:p>Never prune in frost.</text:p></text:note-body></text:note></text:p>"
    "<text:list><text:list-item><text:p>Check the grafts.</text:p></text:list-item>"
    "<text:list-item><text:p>Clear the fallen leaves.</text:p></text:list-item></text:list>"
    '<table:table table:name="Harvest"><table:table-column table:number-columns-repeated="2"/>'
    "<table:table-header-rows><table:table-row>"
    "<table:table-cell><text:p>Variety</text:p></table:table-cell>"
    "<table:table-cell><text:p>Month</text:p></table:table-cell>"
    "</table:table-row></table:table-header-rows>"
    "<table:table-row><table:table-cell><text:p>Russet</text:p></table:table-cell>"
    "<table:table-cell><text:p>October</text:p></table:table-cell></table:table-row></table:table>"
    '<text:p text:style-name="Preformatted_20_Text">yield = trees * 40</text:p>'
    '<text:p text:style-name="Quotations">An orchard remembers every winter.</text:p>'
    "</office:text></office:body></office:document-content>"
)


def build_odt():
    write_zip(
        "sample.odt",
        [
            ("mimetype", "application/vnd.oasis.opendocument.text", False),
            (
                "META-INF/manifest.xml",
                '<?xml version="1.0" encoding="UTF-8"?>'
                '<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3">'
                '<manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.text"/>'
                '<manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>'
                '<manifest:file-entry manifest:full-path="meta.xml" manifest:media-type="text/xml"/>'
                "</manifest:manifest>",
                True,
            ),
            ("content.xml", ODT_CONTENT, True),
            (
                "meta.xml",
                '<?xml version="1.0" encoding="UTF-8"?>'
                f"<office:document-meta {ODF_NS}><office:meta>"
                "<dc:title>Orchard Ledger</dc:title><dc:language>en-GB</dc:language>"
                "</office:meta></office:document-meta>",
                True,
            ),
        ],
    )


if __name__ == "__main__":
    build_docx()
    build_epub()
    build_odt()
