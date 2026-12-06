"""Static run inspector. No server, uploads or code execution."""
from html import escape
from pathlib import Path
from urllib.parse import quote
import json


def generate(run):
    state = run.status()
    sections = []
    for item in state["history"]:
        rid = item["id"]
        if item["event"] != "candidate":
            sections.append("<p><b>" + escape(item["event"]) + "</b> " +
                            escape(rid) + ": " + escape(item.get("evidence", "")) + "</p>")
            continue
        meta = run.metadata(rid)
        stem = quote(meta["model"], safe="")
        prefix = quote(rid, safe="") + "/"
        links = " · ".join('<a href="' + prefix + stem + "." + ext + '">' + label + "</a>"
                           for ext, label in (("html", "Orbit viewer"), ("glb", "GLB"),
                                              ("obj", "OBJ"), ("stl", "STL"), ("json", "Metrics")))
        sections.append('<section><h2>' + escape(meta["model"]) + ' · ' + escape(rid) +
                        '</h2><p>' + ("Checks passed" if meta["ok"] else "Checks failed") +
                        '</p><img loading="lazy" alt="Fixed-view render" src="' + prefix + stem +
                        '.png"><p>' + links + ' · <a href="' + prefix + 'source.py.txt">Source</a></p>' +
                        '<details><summary>Diagnostics and scope</summary><pre>' +
                        escape(json.dumps(meta, indent=2)) + '</pre></details></section>')
    page = """<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>GeoForge Studio</title><style>
body{font:16px system-ui;background:#101820;color:#e9eef2;max-width:1100px;margin:30px auto;padding:0 20px}
section{border:1px solid #495563;border-radius:12px;padding:18px;margin:16px 0}
img{max-width:100%;height:auto} a{color:#8dd6fa} pre{white-space:pre-wrap;overflow-wrap:anywhere}
</style><h1>GeoForge Studio</h1>"""
    page += "<p>Accepted: " + escape(state["accepted"] or "none") + " · Pending: " + escape(state["pending"] or "none") + "</p>"
    page += "<p>Static review of local artifacts. Orbit viewer may need network access for Three.js.</p>"
    page += "".join(sections) + "</html>"
    path = run.root / "studio.html"
    path.write_text(page, encoding="utf-8")
    return path
