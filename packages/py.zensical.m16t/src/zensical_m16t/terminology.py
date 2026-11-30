"""Present only Core-approved terminology and guideline section occurrences.

No term-marker grammar is implemented here. Exact Core source ranges are
projected onto the Markdown input and replaced with per-conversion opaque
tokens. Inline processing then renders those tokens before TOC capture.
"""

from __future__ import annotations

import logging
import posixpath
import uuid
import xml.etree.ElementTree as etree
from urllib.parse import urlsplit, urlunsplit

from markdown.blockprocessors import BlockProcessor
from markdown.inlinepatterns import InlineProcessor
from markdown.preprocessors import Preprocessor
from markdown.treeprocessors import Treeprocessor
from markdown.util import AtomicString

from .frontmatter import parse_document_frontmatter
from .runtime import IndexState, current_page_src
from .urls import reference_href

log = logging.getLogger("zensical_m16t")

_HEADING_TAGS = {f"h{level}" for level in range(1, 7)}
_DIRECTIVE = "::: speckit-terminology"
_TOKEN_PATTERN = r"M16TTERM[0-9a-f]{32}X[0-9]+Z"
_SECTION_TOKEN_PATTERN = r"M16TSECTION[0-9a-f]{32}X[0-9]+Z"


class TermOccurrencePreprocessor(Preprocessor):
    """Project Core positions through the host's known source transformations."""

    def __init__(self, md, state: IndexState, page_src_override: str | None):
        super().__init__(md)
        self.state = state
        self.page_src_override = page_src_override
        self.tokens = {}
        self.section_tokens = {}
        self.section_elements = {}
        self.index = None
        self.from_src = None

    def run(self, lines):
        self.tokens.clear()
        self.section_tokens.clear()
        self.section_elements.clear()
        self.index = self.state.resolve()
        self.from_src = self.page_src_override or current_page_src(self.md)
        document = self.index.documents.get(self.from_src)
        if document is None:
            return lines

        sections = document.get("rule_sections", [])
        if any(item["severity"] == "Error" for item in document.get("diagnostics", [])):
            sections = []
        snapshot = self.index.snapshot
        occurrences = [
            ("declaration", declaration)
            for declaration in snapshot["term_declarations"]
            if declaration["source"]["path"] == self.from_src
        ]
        occurrences.extend(
            ("reference", reference)
            for reference in snapshot["term_references"]
            if reference["source"]["path"] == self.from_src
            and reference["resolved"]
        )
        if not occurrences and not sections:
            return lines

        source = document["text"]
        source_lines = source.split("\n")
        line_offset = self._source_offset(source, source_lines, lines)
        if line_offset is None:
            self._problem(f"cannot project authored marker positions in {self.from_src}")
            return lines

        source_starts = [0]
        for line in source_lines[:-1]:
            source_starts.append(source_starts[-1] + len(line.encode("utf-8")) + 1)
        input_starts = [0]
        for line in lines[:-1]:
            input_starts.append(input_starts[-1] + len(line) + 1)

        def source_byte(position):
            return source_starts[position["line"]] + position["character"]

        def input_character(position):
            source_line = position["line"]
            input_line = source_line - line_offset
            prefix = source_lines[source_line].encode("utf-8")[:position["character"]].decode("utf-8")
            return input_starts[input_line] + len(prefix.expandtabs(self.md.tab_length))

        nonce = uuid.uuid4().hex
        edits = []
        headings = {}
        # Sections share this source projection pass with terms: independent
        # preprocessors would invalidate one another's source offsets.
        for section in sections:
            range_ = section["marker_range"]
            if range_["start"]["line"] < line_offset:
                continue
            token = f"M16TSECTION{nonce}X{len(self.section_tokens)}Z"
            self.section_tokens[token] = section
            # Python-Markdown does not consistently recognize CommonMark's
            # optional heading indentation. Normalize only the Core-approved
            # prefix in rendering input, leaving authored source and labels intact.
            heading_start = {"line": range_["start"]["line"], "character": 0}
            prefix = f"{'#' * section['heading_level']} {token}"
            edits.append((input_character(heading_start), input_character(range_["end"]), prefix))
        for kind, occurrence in occurrences:
            entry = self.index.get(("td", occurrence["id"]))
            if entry is None:
                continue
            range_ = occurrence["source"]["range"]
            if range_["start"]["line"] < line_offset:
                continue
            token = f"M16TTERM{nonce}X{len(self.tokens)}Z"
            self.tokens[token] = (kind, entry)
            heading = occurrence.get("heading") if kind == "reference" else {
                "level": occurrence["heading_level"],
                "range": occurrence["heading_range"],
            }
            if heading and heading["range"]["end"]["line"] > heading["range"]["start"]["line"]:
                key = (heading["range"]["start"]["line"], heading["range"]["start"]["character"])
                group = headings.setdefault(key, {"heading": heading, "occurrences": []})
                group["occurrences"].append((kind, occurrence, token))
            else:
                edits.append((input_character(range_["start"]), input_character(range_["end"]), token))

        source_bytes = source.encode("utf-8")
        for group in headings.values():
            heading = group["heading"]
            first_kind, first, first_token = group["occurrences"][0]
            if first_kind == "declaration":
                label = " ".join(line.strip() for line in first["heading_markdown"].splitlines())
                rendered_heading = f"{'#' * heading['level']} {first_token} {label}"
            else:
                content_range = heading["content_range"]
                content_start = source_byte(content_range["start"])
                content = source_bytes[content_start:source_byte(content_range["end"])]
                replacements = []
                for _, occurrence, token in group["occurrences"]:
                    range_ = occurrence["source"]["range"]
                    replacements.append((source_byte(range_["start"]) - content_start,
                                         source_byte(range_["end"]) - content_start, token.encode()))
                for begin, finish, token in sorted(replacements, reverse=True):
                    content = content[:begin] + token + content[finish:]
                label = " ".join(line.strip() for line in content.decode("utf-8").splitlines())
                rendered_heading = f"{'#' * heading['level']} {label}"
            range_ = heading["range"]
            edits.append((input_character(range_["start"]), input_character(range_["end"]), rendered_heading))

        result = "\n".join(lines)
        for begin, finish, replacement in sorted(edits, reverse=True):
            result = result[:begin] + replacement + result[finish:]
        return result.split("\n")

    def _source_offset(self, source, source_lines, input_lines):
        def normalized(lines):
            result = [line.removesuffix("\r").expandtabs(self.md.tab_length).rstrip() for line in lines]
            while result and not result[-1]:
                result.pop()
            return result

        incoming = normalized(input_lines)
        body_start = parse_document_frontmatter(source)[-1]
        offsets = [0, body_start]
        first_content = body_start
        while first_content < len(source_lines) and not source_lines[first_content].strip():
            first_content += 1
        offsets.append(first_content)
        for offset in dict.fromkeys(offsets):
            if normalized(source_lines[offset:]) == incoming:
                return offset
        return None

    def _problem(self, message):
        if self.state.strict:
            raise ValueError(f"zensical-m16t: {message}")
        log.warning("zensical-m16t: %s", message)


class SectionTokenInlineProcessor(InlineProcessor):
    """Render only section prefixes projected from authoritative Core ranges."""

    def __init__(self, md, occurrences: TermOccurrencePreprocessor):
        super().__init__(_SECTION_TOKEN_PATTERN, md)
        self.occurrences = occurrences

    def handleMatch(self, match, data):
        section = self.occurrences.section_tokens.get(match.group(0))
        if section is None:
            return None, None, None
        element = etree.Element("code", {"class": "ref-code ref-code--rcs"})
        element.text = AtomicString(section["code"])
        self.occurrences.section_elements[element] = section
        return element, match.start(0), match.end(0)


class TermTokenInlineProcessor(InlineProcessor):
    """Render opaque occurrence tokens, not authored marker syntax."""

    def __init__(self, md, occurrences: TermOccurrencePreprocessor):
        super().__init__(_TOKEN_PATTERN, md)
        self.occurrences = occurrences

    def handleMatch(self, match, data):
        occurrence = self.occurrences.tokens.get(match.group(0))
        if occurrence is None:
            return None, None, None
        kind, entry = occurrence
        if kind == "declaration":
            element = etree.Element(
                "span", {"data-m16t-term": entry.qualified_id}
            )
            element.text = AtomicString("")
        else:
            element = etree.Element(
                "a",
                {
                    "class": "m16t-term-reference",
                    "data-m16t-term-reference": entry.qualified_id,
                    "href": reference_href(
                        self.occurrences.from_src, entry.src, entry.anchor
                    ),
                },
            )
            element.text = AtomicString(entry.preferred_term)
        return element, match.start(0), match.end(0)


class TermHeadingTreeprocessor(Treeprocessor):
    """Finalize and verify canonical headings before TOC/permalink capture."""

    def __init__(self, md, occurrences: TermOccurrencePreprocessor):
        super().__init__(md)
        self.occurrences = occurrences

    def run(self, root):
        first_title = next((element for element in root.iter() if element.tag == "h1"), None)
        consumed = set()
        invalid = set()
        for heading in list(root.iter()):
            if heading.tag not in _HEADING_TAGS:
                continue
            declaration = next((child for child in heading if child.get("data-m16t-term") is not None), None)
            marked = declaration is not None
            if declaration is not None:
                identity = declaration.attrib["data-m16t-term"]
                entry = self.occurrences.index[("td", identity)]
                existing = heading.get("id")
                conflict = existing is not None and existing != entry.anchor
                duplicate = any(other is not heading and other.get("id") == entry.anchor for other in root.iter())
                if conflict or duplicate:
                    invalid.add(identity)
                    self.occurrences._problem(f"conflicting custom heading ID for term '{identity}'; the canonical ID is '{entry.anchor}'")
                else:
                    heading.text = (heading.text or "") + (declaration.tail or "").lstrip()
                    heading.remove(declaration)
                    heading.set("id", entry.anchor)
                    consumed.add(identity)

            has_reference = any("m16t-term-reference" in child.get("class", "").split() for child in heading.iter("a"))
            if heading is first_title and (marked or has_reference):
                self._set_host_title("".join(heading.itertext()).strip())

        expected = {entry.qualified_id for kind, entry in self.occurrences.tokens.values() if kind == "declaration"}
        for identity in expected - consumed - invalid:
            invalid.add(identity)
            self.occurrences._problem(f"non-renderable canonical heading for term '{identity}' in {self.occurrences.from_src}")
        for identity in invalid:
            self.occurrences.index.pop(("td", identity), None)
        # In non-strict mode rejected targets stay visibly unresolved.
        invalid_tokens = [(token, (":td:" if kind == "declaration" else ":tr:") + entry.qualified_id)
                          for token, (kind, entry) in self.occurrences.tokens.items()
                          if entry.qualified_id in invalid]
        for element in root.iter():
            identity = element.attrib.pop("data-m16t-term", None)
            if identity is not None:
                element.text = AtomicString(f":td:{identity}")
            reference = element.attrib.pop("data-m16t-term-reference", None)
            if reference in invalid:
                element.tag = "span"
                element.attrib.pop("href", None)
                element.set("class", "m16t-term-unresolved")
                element.text = AtomicString(f":tr:{reference}")
            for token, marker in invalid_tokens:
                if element.text:
                    element.text = element.text.replace(token, marker)
                if element.tail:
                    element.tail = element.tail.replace(token, marker)

    def _set_host_title(self, label):
        if "rendering_context" not in self.md.preprocessors:
            return
        page = self.md.preprocessors["rendering_context"].page
        if getattr(page, "meta", {}).get("title"):
            return
        explicit = getattr(page, "title_override", getattr(page, "_title", None))
        if explicit is None:
            page.title = label


class TerminologyBlockProcessor(BlockProcessor):
    """Expand the standalone discovery directive from the same Core snapshot."""

    def __init__(
        self,
        parser,
        state: IndexState,
        page_src_override: str | None,
        occurrences: TermOccurrencePreprocessor,
    ):
        super().__init__(parser)
        self.state = state
        self.page_src_override = page_src_override
        self.occurrences = occurrences

    def test(self, parent, block):
        return parent is self.parser.root and block.strip() == _DIRECTIVE

    def run(self, parent, blocks):
        blocks.pop(0)
        index = self.state.resolve()
        entries = sorted(
            (entry for entry in index.values() if entry.type == "td"),
            key=lambda entry: (entry.preferred_term, entry.qualified_id),
        )
        if not entries:
            etree.SubElement(
                parent, "p", {"class": "m16t-terminology-empty"}
            ).text = AtomicString("No terminology declarations are available.")
            return

        from_src = self.page_src_override or current_page_src(self.parser.md)
        if not from_src:
            message = "terminology links need the current page's source path"
            if self.state.strict:
                raise ValueError(f"zensical-m16t: {message}")
            log.warning("zensical-m16t: %s", message)

        table = etree.SubElement(parent, "table")
        etree.SubElement(table, "caption").text = AtomicString("Terminology")
        header = etree.SubElement(etree.SubElement(table, "thead"), "tr")
        for label in ("Term", "Definition"):
            etree.SubElement(header, "th", {"scope": "col"}).text = AtomicString(label)
        body = etree.SubElement(table, "tbody")
        for entry in entries:
            row = etree.SubElement(body, "tr")
            term = etree.SubElement(row, "td")
            if from_src:
                etree.SubElement(
                    term,
                    "a",
                    {
                        "href": reference_href(
                            from_src, entry.src, entry.anchor
                        )
                    },
                ).text = AtomicString(entry.preferred_term)
            else:
                term.text = AtomicString(
                    f"{entry.preferred_term} (link unavailable)"
                )
            definition = etree.SubElement(
                row, "td", {"data-m16t-definition-src": entry.src}
            )
            self.parser.parseChunk(definition, self._definition_markdown(entry, index))

    def _definition_markdown(self, entry, index):
        """Replace Core-approved references with tokens before Markdown parsing."""
        markdown = entry.definition or ""
        declaration = next(
            item
            for item in index.snapshot["term_declarations"]
            if item["id"] == entry.qualified_id
        )
        definition_range = declaration["definition_range"]
        document = index.documents[entry.src]["text"]
        lines = document.split("\n")
        starts = [0]
        for line in lines[:-1]:
            starts.append(starts[-1] + len(line.encode("utf-8")) + 1)

        def offset(position):
            return starts[position["line"]] + position["character"]

        begin = offset(definition_range["start"])
        end = offset(definition_range["end"])
        edits = []
        for reference in index.snapshot["term_references"]:
            if reference["source"]["path"] != entry.src:
                continue
            range_ = reference["source"]["range"]
            reference_begin = offset(range_["start"])
            reference_end = offset(range_["end"])
            target = index.get(("td", reference["id"]))
            if (
                not reference["resolved"]
                or target is None
                or reference_begin < begin
                or reference_end > end
            ):
                continue
            token = f"M16TTERM{uuid.uuid4().hex}X0Z"
            self.occurrences.tokens[token] = ("reference", target)
            edits.append((reference_begin - begin, reference_end - begin, token))

        rendered = markdown.encode("utf-8")
        for start, finish, token in sorted(edits, reverse=True):
            rendered = rendered[:start] + token.encode() + rendered[finish:]
        return rendered.decode("utf-8")


class DefinitionLinkTreeprocessor(Treeprocessor):
    """Keep copied Markdown links relative to their canonical source."""

    def __init__(self, md, page_src_override):
        super().__init__(md)
        self.page_src_override = page_src_override

    def run(self, root):
        from_src = self.page_src_override or current_page_src(self.md)
        for definition in root.iter("td"):
            definition_src = definition.attrib.pop(
                "data-m16t-definition-src", None
            )
            if definition_src is None or not from_src:
                continue
            for child in definition.iter():
                if "m16t-term-reference" in child.get("class", "").split():
                    continue
                attribute = (
                    "href" if child.tag == "a" else "src" if child.tag == "img" else None
                )
                if attribute is None or attribute not in child.attrib:
                    continue
                parsed = urlsplit(child.attrib[attribute])
                if parsed.scheme or parsed.netloc or parsed.path.startswith("/"):
                    continue
                target = (
                    posixpath.normpath(
                        posixpath.join(posixpath.dirname(definition_src), parsed.path)
                    )
                    if parsed.path
                    else definition_src
                )
                relative = posixpath.relpath(
                    target, start=posixpath.dirname(from_src) or "."
                )
                child.attrib[attribute] = urlunsplit(
                    ("", "", relative, parsed.query, parsed.fragment)
                )


def register_terminology(md, state, page_src_override):
    """Join the existing extension pipeline without a site-wide plugin."""
    occurrences = TermOccurrencePreprocessor(md, state, page_src_override)
    # After whitespace normalization (30), before fenced/HTML preprocessing.
    md.preprocessors.register(occurrences, "m16t_term_occurrences", 27)
    md.inlinePatterns.register(
        TermTokenInlineProcessor(md, occurrences), "m16t_term_token", 176
    )
    md.inlinePatterns.register(
        SectionTokenInlineProcessor(md, occurrences), "m16t_section_token", 176
    )
    # Explicit attributes run at 8; TOC captures labels and permalinks at 5.
    md.treeprocessors.register(
        DefinitionLinkTreeprocessor(md, page_src_override),
        "m16t_definition_links",
        15,
    )
    md.treeprocessors.register(
        TermHeadingTreeprocessor(md, occurrences), "m16t_term_headings", 7
    )
    # Indented code (80) retains priority; nested containers are not standalone.
    md.parser.blockprocessors.register(
        TerminologyBlockProcessor(md.parser, state, page_src_override, occurrences),
        "m16t_terminology",
        75,
    )
    return occurrences
