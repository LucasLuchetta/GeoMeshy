"""Loopback-only Character Creator web service, no external dependencies."""
import argparse
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
from pathlib import Path
from urllib.parse import urlparse

from .character import Character

ROOT=Path(__file__).resolve().parents[1]
VENDOR=ROOT.parents[1]/"crates/geomeshy-render/web/vendor/three"
WEB=ROOT/"creator_web"


def serve(source_root=None,port=8765):
    characters={"quaternius":Character()}
    if source_root is not None:
        characters["makehuman_cc0"]=Character("makehuman_cc0",source_root=source_root,triangle_budget=30000)

    class Handler(BaseHTTPRequestHandler):
        def send_bytes(self,data,kind,status=200,extra=None):
            self.send_response(status)
            self.send_header("Content-Type",kind)
            self.send_header("Content-Length",str(len(data)))
            self.send_header("Cache-Control","no-store")
            self.send_header("X-Content-Type-Options","nosniff")
            for k,v in (extra or {}).items():
                self.send_header(k,v)
            self.end_headers()
            self.wfile.write(data)

        def send_json(self,obj,status=200):
            self.send_bytes(json.dumps(obj,allow_nan=False).encode(),"application/json",status)

        def do_GET(self):
            path=urlparse(self.path).path
            if path=="/api/discover":
                return self.send_json({k:c.discover() for k,c in characters.items()})
            if path=="/":
                file=WEB/"index.html"
            elif path=="/creator.js":
                file=WEB/"creator.js"
            elif path.startswith("/vendor/"):
                file=(VENDOR/path.removeprefix("/vendor/")).resolve()
                if not file.is_relative_to(VENDOR.resolve()) or file.suffix!=".js":
                    return self.send_error(404)
            else:
                return self.send_error(404)
            if not file.is_file():
                return self.send_error(404)
            return self.send_bytes(file.read_bytes(),"text/html; charset=utf-8" if file.suffix==".html" else "text/javascript")

        def do_POST(self):
            if self.path!="/api/build":
                return self.send_error(404)
            if self.headers.get("Content-Type","").split(";")[0]!="application/json":
                return self.send_json({"error":"expected application/json"},415)
            try:
                length=int(self.headers.get("Content-Length","0"))
                if not 0<length<=65536:
                    return self.send_json({"error":"invalid body length"},400)
                data=json.loads(self.rfile.read(length))
                c=characters[data["anatomy"]]
                c.apply_preset("neutral")
                c._rig=False
                if "recipe" in data:
                    c.load_recipe(data["recipe"])
                else:
                    c.apply_preset(data.get("preset","neutral"))
                    c.morph(**data.get("weights",{}))
                blob,report=c.export_bytes()
                summary={"recipe":c.recipe(),"triangles":report["triangles"],
                         "surface_quality":report["surface_quality"],
                         "artistic_approval":False}
                # Compact metadata alongside actual GLB bytes.
                header=json.dumps(summary,separators=(",",":"),ensure_ascii=True,allow_nan=False)
                if len(header)>16000:
                    raise ValueError("metadata exceeds response limit")
                return self.send_bytes(blob,"model/gltf-binary",extra={"X-Character-Metadata":header})
            except (ValueError,KeyError,TypeError,OSError) as exc:
                return self.send_json({"error":str(exc)},400)

    with HTTPServer(("127.0.0.1",port),Handler) as server:
        print(f"GeoMeshy Character Creator: http://127.0.0.1:{port}",flush=True)
        server.serve_forever()


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--port",type=int,default=8765)
    p.add_argument("--source-root",type=Path)
    a=p.parse_args()
    serve(a.source_root,a.port)
