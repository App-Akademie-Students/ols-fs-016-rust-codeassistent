"""Erzeugt eval/report.html aus den beiden Auswertungsdateien.

Aufruf im Projektstamm: python eval/report.py
"""

import re
from html import escape
from pathlib import Path
from statistics import median

import plotly.graph_objects as go
from plotly.subplots import make_subplots

EVAL = Path(__file__).parent
OPEN = "offen"
CATEGORIES = ["Input", "Output", "Cache geschrieben", "Cache gelesen"]
BLUE, ORANGE = "#2a78d6", "#eb6834"
INK, MUTED, GRID = "#0b0b0b", "#52514e", "#e4e3df"
UUID = r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"


# --- Einlesen ---------------------------------------------------------------

def without_code_blocks(text):
    """Antworttexte und Prompts enthalten eigene Überschriften; vorher entfernen."""
    return re.sub(r"^(~~~~|```).*?^\1[ \t]*$", "", text, flags=re.M | re.S)


def tables(text):
    """Alle Markdown-Tabellen als Listen von {Spaltenname: Zelle}."""
    result = []
    for block in re.findall(r"(?:^\|.*\n?)+", text, flags=re.M):
        rows = [[c.strip() for c in line.strip().strip("|").split("|")] for line in block.splitlines()]
        result.append([dict(zip(rows[0], row)) for row in rows[2:]])
    return result


def number(cell):
    """'1.405' -> 1405; fehlende oder unlesbare Werte -> None."""
    digits = (cell or "").strip().replace(".", "")
    return int(digits) if digits.isdigit() else None


def read_sessions():
    """Je Claude-Sitzung der höchste kumulative Stand (nach Gesamttokens)."""
    text = (EVAL / "dev-evaluation.md").read_text(encoding="utf-8")
    session_of, shared_with = {}, {}
    for line in text.splitlines():
        run, uuid = re.search(r"\bD\d\d\b", line), re.search(UUID, line)
        if line.startswith("Messwerte") and run and uuid:
            session_of[run.group()] = uuid.group()
            shared = re.search(r"gemeinsam mit (D\d\d Lauf \d+)", line)
            if shared:
                shared_with[uuid.group()] = shared.group(1)

    sessions = {}
    for row in tables(text)[0]:
        run = row["Lauf"]
        key = session_of.get(run, f"unbekannt-{run}")
        entry = sessions.setdefault(key, {"id": session_of.get(run), "runs": [], "total": None,
                                          "values": dict.fromkeys(CATEGORIES)})
        entry["runs"].append(run)
        if key in shared_with and shared_with[key] not in entry["runs"]:
            entry["runs"].append(shared_with[key])
        total = number(row.get("Gesamttokens"))
        if total is not None and (entry["total"] is None or total > entry["total"]):
            entry["total"] = total
            entry["values"] = {c: number(row.get(c)) for c in CATEGORIES}
    return list(sessions.values())


def question_texts():
    """Wortlaut der Fragen aus den aufgezeichneten Nutzernachrichten."""
    text = (EVAL / "runtime-evaluation.md").read_text(encoding="utf-8")
    return dict(re.findall(r"^#### Nutzernachricht (\S+)\n.*?^## Frage\n\n(.+?)$", text, flags=re.M | re.S))


def read_runtime():
    text = without_code_blocks((EVAL / "runtime-evaluation.md").read_text(encoding="utf-8"))
    runs = []
    for section in re.split(r"^## ", text, flags=re.M)[1:]:
        found = tables(section)
        meta = next((t[0] for t in found if t and "Datum (UTC)" in t[0]), None)
        requests = next((t for t in found if t and "Wdh." in t[0]), None)
        if not meta or not requests:
            continue
        limit_cell = next((v for k, v in meta.items() if k.startswith("context_length")), "")
        limits = {number(part) for part in limit_cell.split("/")}
        # Nur ein eindeutiger Wert (vor = nach der Messung) gilt als aktives Limit.
        limit = limits.pop() if len(limits) == 1 else None
        runs.append({
            "run": meta.get("Lauf") or OPEN,
            "date": (meta.get("Datum (UTC)") or OPEN)[:10],
            "variant": (meta.get("Variante") or OPEN).split(" (")[0],
            "model": meta.get("Modell") or OPEN,
            "limit": limit or None,
            "requests": requests,
        })
    return runs


# --- Darstellung ------------------------------------------------------------

def fmt(value):
    if value is None:
        return OPEN
    return f"{value:,.1f}".replace(",", " ").removesuffix(".0").replace(".", ",").replace(" ", ".")


def table(headers, rows):
    head = "".join(f"<th>{escape(h)}</th>" for h in headers)
    body = "".join("<tr>" + "".join(f"<td>{escape(str(c))}</td>" for c in row) + "</tr>" for row in rows)
    return f'<div class="scroll"><table><thead><tr>{head}</tr></thead><tbody>{body}</tbody></table></div>'


def chart_html(figure):
    figure.update_layout(template="plotly_white", separators=",.", paper_bgcolor="white",
                         plot_bgcolor="white", font=dict(family="system-ui, sans-serif", color=INK))
    figure.update_xaxes(gridcolor=GRID, tickformat=",d")
    # plotly.js wird einmal im Kopf eingebettet.
    return figure.to_html(full_html=False, include_plotlyjs=False,
                          config={"displaylogo": False, "responsive": True})


def development_section(sessions):
    labels = ["+".join(s["runs"]) for s in sessions]
    figure = make_subplots(rows=2, cols=2, subplot_titles=CATEGORIES,
                           horizontal_spacing=0.12, vertical_spacing=0.1)
    for index, category in enumerate(CATEGORIES):
        values = [s["values"][category] for s in sessions]
        figure.add_trace(go.Bar(
            x=[v or 0 for v in values], y=labels, orientation="h", marker_color=BLUE, name=category,
            text=[fmt(v) for v in values], textposition="outside", cliponaxis=False,
            textfont_color=MUTED, customdata=[fmt(v) for v in values],
            hovertemplate="%{y}: %{customdata} Tokens<extra>" + category + "</extra>",
        ), row=index // 2 + 1, col=index % 2 + 1)
        figure.update_xaxes(range=[0, max([v or 0 for v in values] + [1]) * 1.28],
                            row=index // 2 + 1, col=index % 2 + 1)
    figure.update_yaxes(autorange="reversed", type="category", dtick=1)
    figure.update_layout(height=max(600, 50 * len(sessions) + 200), showlegend=False,
                         margin=dict(l=60, r=30, t=40, b=30))

    rows = [["+".join(s["runs"]), (s["id"] or OPEN)[:8],
             *(fmt(s["values"][c]) for c in CATEGORIES), fmt(s["total"])] for s in sessions]
    totals, incomplete = [], 0
    for column in [*CATEGORIES, None]:
        values = [s["values"][column] if column else s["total"] for s in sessions]
        known = [v for v in values if v is not None]
        incomplete = max(incomplete, len(values) - len(known))
        totals.append(fmt(sum(known) if known else None))
    rows.append(["Summe", f"{len(sessions)} Sitzungen", *totals])
    note = f" In der Summe fehlen offene Werte aus bis zu {incomplete} Sitzung(en)." if incomplete else ""
    return (
        "<h2>Entwicklungstokens nach Kategorie</h2>"
        "<p>Je Claude-Sitzung zählt der höchste kumulative Stand einmal. Jedes Diagramm hat eine "
        "eigene Skala. Die Abfragen erfolgten vor Abschluss der Läufe; die letzten Schritte fehlen."
        f"{note}</p>"
        + chart_html(figure)
        + table(["Lauf", "Sitzung", *CATEGORIES, "Gesamttokens"], rows)
    )


def question_rows(run, question):
    rows = [r for r in run["requests"] if r["Frage"] == question]
    return {number(r["Wdh."]): r for r in rows}


def quality(repeats, column):
    ratings = [repeats.get(i, {}).get(column, "").lower() for i in (1, 2, 3)]
    if any(r not in ("ja", "nein") for r in ratings):
        return OPEN
    return f"{ratings.count('ja')}/3"


def three(repeats, column):
    values = [number(repeats.get(i, {}).get(column)) for i in (1, 2, 3)]
    return values, (median(values) if None not in values else None)


def run_label(run):
    return f"Lauf {run['run']} · {run['date']} · {run['variant']}"


def comparison_table(runs, question):
    rows = []
    for run in runs:
        repeats = question_rows(run, question)
        times, time_median = three(repeats, "Antwortzeit (ms)")
        rows.append([
            run_label(run), run["model"],
            quality(repeats, "Quellen richtig"), quality(repeats, "Fachlich richtig"),
            *(fmt(t) for t in times), fmt(time_median),
            fmt(three(repeats, "Eingabetokens")[1]), fmt(three(repeats, "Ausgabetokens")[1]),
        ])
    return table(["Durchlauf", "Modell", "Quellenqualität", "Antwortqualität", "Zeit 1 (ms)",
                  "Zeit 2 (ms)", "Zeit 3 (ms)", "Median Zeit (ms)", "Median Eingabe",
                  "Median Ausgabe"], rows)


def peak(run, question):
    """Einzelmessung mit der höchsten Summe aus Ein- und Ausgabetokens."""
    measured = []
    for repeat, row in question_rows(run, question).items():
        pair = number(row.get("Eingabetokens")), number(row.get("Ausgabetokens"))
        if None not in pair:
            measured.append((repeat, *pair))
    best = max(measured, key=lambda m: m[1] + m[2], default=(None, None, None))
    return best, 3 - len(measured)


def context_chart(runs, question, x_max):
    labels, inputs, outputs, repeats, notes, figure = [], [], [], [], [], go.Figure()
    for position, run in enumerate(runs):
        (repeat, tokens_in, tokens_out), missing = peak(run, question)
        labels.append(f"Lauf {run['run']} · {run['date']}<br>{run['variant']}")
        inputs.append(tokens_in or 0)
        outputs.append(tokens_out or 0)
        repeats.append(repeat or OPEN)
        if repeat is None:
            note = OPEN
        else:
            total = tokens_in + tokens_out
            note = f"Wdh. {repeat}: {fmt(tokens_in)} + {fmt(tokens_out)} = {fmt(total)} Tokens"
            if run["limit"]:
                share = f"{total / run['limit'] * 100:.1f}".replace(".", ",")
                note += f" · Auslastung {share} % von {fmt(run['limit'])}"
        if missing and repeat is not None:
            note += f" · {missing} Messung(en) offen"
        notes.append(note)
        figure.add_annotation(x=0, y=position - 0.42, text=escape(note), showarrow=False,
                              xanchor="left", yanchor="bottom", font=dict(color=MUTED, size=12))
        if run["limit"]:
            figure.add_shape(type="line", x0=run["limit"], x1=run["limit"], y0=position - 0.3,
                             y1=position + 0.4, line=dict(color=INK, width=2, dash="dash"))
            figure.add_annotation(x=run["limit"], y=position - 0.3, text=f"Limit {fmt(run['limit'])}",
                                  showarrow=False, xanchor="right", yanchor="middle",
                                  xshift=-4, font=dict(size=12))

    positions = list(range(len(runs)))
    for name, values, color in (("Eingabe", inputs, BLUE), ("Ausgabe", outputs, ORANGE)):
        figure.add_trace(go.Bar(
            x=values, y=positions, orientation="h", name=name, width=0.36, offset=-0.05,
            marker=dict(color=color, line=dict(color="white", width=1)), customdata=repeats,
            hovertemplate=f"{name}: %{{x:,d}} Tokens (Wdh. %{{customdata}})<extra></extra>",
        ))
    figure.update_xaxes(range=[0, x_max], title_text="Tokens")
    figure.update_yaxes(tickvals=positions, ticktext=labels, range=[len(runs) - 0.5, -0.55],
                        showgrid=False, zeroline=False)
    figure.update_layout(barmode="stack", height=110 * len(runs) + 130,
                         legend=dict(orientation="h", traceorder="normal", y=1.02, yanchor="bottom", x=0),
                         margin=dict(l=170, r=30, t=40, b=45))
    return chart_html(figure)


def runtime_section(runs):
    if not runs:
        return f"<h2>D12-Durchläufe</h2><p>{OPEN}: keine Messdaten vorhanden.</p>"
    questions = sorted({r["Frage"] for run in runs for r in run["requests"]})
    sums = [run["limit"] or 0 for run in runs]
    for run in runs:
        for question in questions:
            (repeat, tokens_in, tokens_out), _ = peak(run, question)
            if repeat is not None:
                sums.append(tokens_in + tokens_out)
    x_max = max(sums + [1]) * 1.05  # gleiche Skala für alle Fragen
    parts = [
        "<h2>D12-Durchläufe je Testfrage</h2>"
        "<p>Qualität: Anzahl richtiger Antworten aus drei Wiederholungen, bewertet durch Claude "
        "(keine Zweitbewertung). Balken: die Einzelmessung mit der höchsten Summe aus Ein- und "
        "Ausgabetokens. Auslastung = (Eingabe + Ausgabe) / context_length × 100 %, rechnerisch.</p>"
    ]
    texts = question_texts()
    for question in questions:
        parts.append(f"<h3>{escape(question)}: {escape(texts.get(question, OPEN))}</h3>")
        parts.append(comparison_table(runs, question))
        parts.append(context_chart(runs, question, x_max))
    return "".join(parts)


def main():
    from plotly.offline import get_plotlyjs

    page = f"""<!DOCTYPE html>
<html lang="de">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Evaluationsbericht Rust-Codeassistent</title>
<style>
  body {{ font-family: system-ui, sans-serif; color: {INK}; background: white;
         max-width: 1100px; margin: 0 auto; padding: 24px; line-height: 1.45; }}
  h2 {{ margin-top: 40px; }}
  .scroll {{ overflow-x: auto; }}
  table {{ border-collapse: collapse; width: 100%; font-size: 13px; font-variant-numeric: tabular-nums; }}
  th, td {{ border-bottom: 1px solid {GRID}; padding: 5px 8px; text-align: right; vertical-align: top; }}
  th:first-child, td:first-child {{ text-align: left; }}
</style>
<script>{get_plotlyjs()}</script>
</head>
<body>
<h1>Evaluationsbericht Rust-Codeassistent</h1>
<p>Quellen: <code>eval/dev-evaluation.md</code> und <code>eval/runtime-evaluation.md</code>.
Nicht belegte Werte sind als „{OPEN}“ gekennzeichnet.</p>
{development_section(read_sessions())}
{runtime_section(read_runtime())}
</body>
</html>
"""
    target = EVAL / "report.html"
    target.write_text(page, encoding="utf-8")
    print(f"{target.name}: {target.stat().st_size / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
