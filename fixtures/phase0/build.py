import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from content import DOCUMENTS, KIND

OUT_DIR = Path(__file__).resolve().parent
LATEX_RUNS = 2
INLINE_CODE = re.compile(r"\{\{(.+?)\}\}")
FOOTNOTE = re.compile(r"\[\[fn:(.+?)\]\]")
UNIT = {
    "FOOTNOTE": "footnote",
    "LIST_ITEM": "list_item",
    "CAPTION": "caption",
    "REFERENCE": "reference",
}
UNTRANSLATED_KINDS = {KIND["CODE"], KIND["EQUATION"], UNIT["REFERENCE"]}
LATEX_SPECIALS = {
    "\\": r"\textbackslash{}",
    "&": r"\&",
    "%": r"\%",
    "$": r"\$",
    "#": r"\#",
    "_": r"\_",
    "{": r"\{",
    "}": r"\}",
    "~": r"\textasciitilde{}",
    "^": r"\textasciicircum{}",
}

PREAMBLES = {
    "book": r"""\documentclass[11pt]{article}
\usepackage[paperwidth=5.5in,paperheight=8.5in,top=0.8in,bottom=0.8in,inner=0.7in,outer=0.7in]{geometry}
\usepackage{fancyhdr}
\pagestyle{fancy}\fancyhf{}
\fancyhead[C]{\small\itshape TITLE}
\fancyfoot[C]{\small\thepage}
\renewcommand{\headrulewidth}{0pt}
""",
    "technical": r"""\documentclass[10pt]{article}
\usepackage[paperwidth=7in,paperheight=9.25in,top=0.85in,bottom=0.8in,left=0.85in,right=0.85in]{geometry}
\usepackage{fancyhdr}
\pagestyle{fancy}\fancyhf{}
\fancyhead[L]{\small TITLE}
\fancyhead[R]{\small\thepage}
""",
    "academic": r"""\documentclass[11pt,twocolumn]{article}
\usepackage[letterpaper,top=1in,bottom=1in,left=0.9in,right=0.9in,columnsep=0.3in]{geometry}
\usepackage{fancyhdr}
\pagestyle{fancy}\fancyhf{}
\fancyhead[L]{\small\itshape Local MT of Technical Books}
\fancyhead[R]{\small\thepage}
""",
}

COMMON_PREAMBLE = r"""\usepackage[T1]{fontenc}
\usepackage[utf8]{inputenc}
\usepackage{lmodern}
\usepackage{microtype}
\usepackage{listings}
\usepackage{booktabs}
\usepackage{tikz}
\usepackage{caption}
\usepackage{amsmath}
\usepackage{url}
\lstset{basicstyle=\ttfamily\small,columns=fullflexible,keepspaces=true,frame=none,xleftmargin=1em,upquote=true,breaklines=true}
\captionsetup{labelformat=empty,font=small}
\setlength{\parskip}{0pt}
"""

FIGURES = {
    "append_only_log": r"""\begin{tikzpicture}[font=\ttfamily\small]
\foreach \x/\label in {0/a: 42,2.3/b: 17,4.6/a: 43,6.9/c: 8} {\draw[rounded corners=3pt] (\x,0) rectangle ++(2,0.8); \node at (\x+1,0.4) {\label};}
\draw[->,thick] (9.1,0.4) -- (10.3,0.4);
\node[anchor=west] at (0,1.15) {segment file};
\node at (9.7,-0.3) {append};
\end{tikzpicture}""",
}


def escape(text):
    return "".join(LATEX_SPECIALS.get(char, char) for char in text)


def inline_to_latex(text):
    parts = []
    cursor = 0
    for match in re.finditer(r"\{\{(.+?)\}\}|\[\[fn:(.+?)\]\]|(https?://\S+?)(?=[\s.,;)]*(?:\s|$))", text):
        parts.append(escape(text[cursor:match.start()]))
        code, footnote, url = match.groups()
        if code is not None:
            parts.append(r"\texttt{" + escape(code) + "}")
        elif footnote is not None:
            parts.append(r"\footnote{" + escape(footnote) + "}")
        else:
            parts.append(r"\url{" + url + "}")
        cursor = match.end()
    parts.append(escape(text[cursor:]))
    return "".join(parts)


def plain_text(text):
    return INLINE_CODE.sub(r"\1", FOOTNOTE.sub("", text)).strip()


def table_latex(rows, caption, layout):
    columns = "l" + "r" * (len(rows[0]) - 1) if layout != "academic" else "l" + "c" * (len(rows[0]) - 1)
    header = " & ".join(escape(cell) for cell in rows[0]) + r" \\"
    body = "\n".join(" & ".join(escape(cell) for cell in row) + r" \\" for row in rows[1:])
    size = r"\footnotesize" if layout == "academic" else r"\small"
    fit_open = r"\resizebox{\columnwidth}{!}{" if layout == "academic" else ""
    fit_close = "}" if layout == "academic" else ""
    return (
        r"\begin{table}[h]\centering" + size + "\n"
        + r"\caption{" + escape(caption) + "}\n"
        + fit_open + r"\begin{tabular}{" + columns + "}\n\\toprule\n" + header + "\n\\midrule\n" + body + "\n\\bottomrule\n\\end{tabular}" + fit_close + "\n\\end{table}"
    )


def element_latex(element, layout):
    kind = element[0]
    if kind == KIND["CHAPTER"]:
        return r"{\LARGE\bfseries " + escape(element[1]) + r"\par}\vspace{1.2em}"
    if kind == KIND["HEADING"]:
        return r"\vspace{0.8em}{\large\bfseries " + escape(element[1]) + r"\par}\vspace{0.4em}"
    if kind == KIND["PARAGRAPH"]:
        return inline_to_latex(element[1]) + "\n"
    if kind == KIND["CODE"]:
        return "\\begin{lstlisting}\n" + element[1] + "\n\\end{lstlisting}"
    if kind == KIND["FIGURE"]:
        width = r"\columnwidth" if layout == "academic" else r"\textwidth"
        return r"\begin{figure}[h]\centering\resizebox{" + width + "}{!}{" + FIGURES[element[1]] + r"}\caption{" + escape(element[2]) + r"}\end{figure}"
    if kind == KIND["TABLE"]:
        return table_latex(element[1], element[2], layout)
    if kind == KIND["LIST"]:
        return "\\begin{itemize}\n" + "\n".join(r"\item " + inline_to_latex(item) for item in element[1]) + "\n\\end{itemize}"
    if kind == KIND["EQUATION"]:
        return "\\begin{equation}\n" + element[1] + "\n\\end{equation}"
    if kind == KIND["ABSTRACT"]:
        return ""
    if kind == KIND["REFERENCES"]:
        return r"\vspace{0.8em}{\large\bfseries References\par}\vspace{0.4em}{\small" + "\n".join(escape(item) + r"\par" for item in element[1]) + "}"
    raise ValueError(kind)


def document_latex(document):
    layout = document["layout"]
    preamble = PREAMBLES[layout].replace("TITLE", escape(document["title"])) + COMMON_PREAMBLE
    body = "\n\n".join(element_latex(element, layout) for element in document["elements"])
    if layout == "academic":
        abstract = next(element[1] for element in document["elements"] if element[0] == KIND["ABSTRACT"])
        front = (
            r"\twocolumn[\begin{center}{\Large\bfseries " + escape(document["title"]) + r"\par}\vspace{0.6em}"
            + escape(document["author"]) + r"\\{\small\itshape " + escape(document["affiliation"]) + r"}\end{center}"
            + r"\begin{quote}\small\textbf{Abstract.} " + escape(abstract) + r"\end{quote}\vspace{1em}]"
        )
    else:
        front = r"\thispagestyle{fancy}"
    return preamble + "\\begin{document}\n" + front + "\n\\noindent\n" + body + "\n\\end{document}\n"


def units(document):
    sequence = []
    for element in document["elements"]:
        kind = element[0]
        if kind in (KIND["CHAPTER"], KIND["HEADING"], KIND["ABSTRACT"], KIND["CODE"], KIND["EQUATION"]):
            sequence.append((kind, element[1]))
        elif kind == KIND["PARAGRAPH"]:
            sequence.append((kind, plain_text(element[1])))
            sequence.extend((UNIT["FOOTNOTE"], note) for note in FOOTNOTE.findall(element[1]))
        elif kind == KIND["LIST"]:
            sequence.extend((UNIT["LIST_ITEM"], plain_text(item)) for item in element[1])
        elif kind == KIND["FIGURE"]:
            sequence.append((UNIT["CAPTION"], element[2]))
        elif kind == KIND["TABLE"]:
            sequence.append((UNIT["CAPTION"], element[2]))
            sequence.append((kind, element[1]))
        elif kind == KIND["REFERENCES"]:
            sequence.extend((UNIT["REFERENCE"], item) for item in element[1])
    return [
        {"doc": document["id"], "seq": index, "kind": kind, "translate": kind not in UNTRANSLATED_KINDS, **({"cells": value} if kind == KIND["TABLE"] else {"text": value})}
        for index, (kind, value) in enumerate(sequence, start=1)
    ]


def compile_pdf(document, work_dir):
    tex_path = work_dir / f"{document['id']}.tex"
    tex_path.write_text(document_latex(document), encoding="utf-8")
    for _ in range(LATEX_RUNS):
        result = subprocess.run(["pdflatex", "-interaction=nonstopmode", "-halt-on-error", tex_path.name], cwd=work_dir, capture_output=True, text=True)
        if result.returncode != 0:
            sys.stderr.write(result.stdout[-3000:])
            raise SystemExit(f"pdflatex failed for {document['id']}")
    shutil.copy(work_dir / f"{document['id']}.pdf", OUT_DIR / f"{document['id']}.pdf")
    shutil.copy(tex_path, OUT_DIR / f"{document['id']}.tex")


def main():
    with tempfile.TemporaryDirectory() as temp:
        for document in DOCUMENTS:
            compile_pdf(document, Path(temp))
    with open(OUT_DIR / "paragraphs.jsonl", "w", encoding="utf-8") as out:
        for document in DOCUMENTS:
            for unit in units(document):
                out.write(json.dumps(unit, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
