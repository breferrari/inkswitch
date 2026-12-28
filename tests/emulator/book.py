"""Makes a book for the emulated card, without any tool but Python."""
import io
import struct
import zipfile

def book(title, pages):
    """An EPUB with a chapter for each page. A number on each line says which page a picture shows."""
    names = [f"c{i}.xhtml" for i in range(pages)]
    items = "".join(f'<item id="c{i}" href="{n}" media-type="application/xhtml+xml"/>' for i, n in enumerate(names))
    spine = "".join(f'<itemref idref="c{i}"/>' for i in range(pages))
    points = "".join(f'<navPoint id="n{i}" playOrder="{i + 1}"><navLabel><text>Page {i + 1}</text></navLabel>'
                     f'<content src="{n}"/></navPoint>' for i, n in enumerate(names))
    head = '<?xml version="1.0" encoding="UTF-8"?>'
    files = {
        "META-INF/container.xml": f'{head}<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">'
        '<rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>',
        "book.opf": f'{head}<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="id">'
        '<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">'
        f'<dc:title>{title}</dc:title><dc:language>en</dc:language><dc:identifier id="id">{title}</dc:identifier>'
        '<dc:creator>inkswitch</dc:creator></metadata><manifest>'
        f'<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>{items}</manifest>'
        f'<spine toc="ncx">{spine}</spine></package>',
        "toc.ncx": f'{head}<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1"><head/>'
        f'<docTitle><text>{title}</text></docTitle><navMap>{points}</navMap></ncx>',
    }
    for i, name in enumerate(names):
        lines = "".join(f"<p>Page {i + 1}, line {line}</p>" for line in range(1, 9))
        files[name] = (f'{head}<html xmlns="http://www.w3.org/1999/xhtml"><head><title>Page {i + 1}</title></head>'
                       f"<body>{lines}</body></html>")
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w") as archive:
        archive.writestr("mimetype", "application/epub+zip", zipfile.ZIP_STORED)
        for name, text in files.items():
            archive.writestr(name, text, zipfile.ZIP_DEFLATED)
    return out.getvalue()
