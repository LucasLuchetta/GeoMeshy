"""Optional local MCP interface. Only run against a trusted workspace.

By default it only exposes reading. --allow-build enables execution of trusted
Python model files and mutation of local modeling runs; it is NOT a sandbox.
"""
from __future__ import annotations

import argparse
from pathlib import Path
from .workflow import Run, read
from .studio import generate


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--workspace", required=True, type=Path)
    p.add_argument("--allow-build", action="store_true")
    a = p.parse_args()
    root = a.workspace.resolve(strict=True)
    if not root.is_dir():
        p.error("workspace must be a directory")
    try:
        from mcp.server.fastmcp import FastMCP
    except ImportError:
        p.error("install the optional MCP SDK: pip install -e '.[mcp]'")
    server = FastMCP("GeoForge")

    def scoped(path):
        relative = Path(path)
        if relative.is_absolute():
            raise ValueError("use workspace-relative paths")
        full = (root / relative).resolve()
        if not full.is_relative_to(root):
            raise ValueError("path escapes workspace")
        return full

    @server.tool()
    def run_status(run: str) -> dict:
        """Inspect the accepted and pending revisions of a local run."""
        return Run(scoped(run)).status()

    @server.tool()
    def inspect_revision(run: str, revision: str) -> dict:
        """Read geometric report and diagnostics for a revision."""
        r = Run(scoped(run))
        scoped(str((r.revision(revision)).relative_to(root)))
        return {"metadata": r.metadata(revision), "report": r.report(revision)}

    if a.allow_build:
        @server.tool()
        def init_run(run: str, plan: str) -> dict:
            """Initialize a new run from a workspace-relative JSON plan."""
            return Run(scoped(run)).init(read(scoped(plan)))

        @server.tool()
        def build_candidate(run: str, model: str, changes: list[str] | None = None,
                            removals: list[str] | None = None) -> dict:
            """Execute a trusted local Python model and validate candidate geometry."""
            return Run(scoped(run)).candidate(scoped(model), changes, removals or [])

        @server.tool()
        def decide_candidate(run: str, accept: bool, evidence: str) -> dict:
            """Accept or reject after visual review; a failed gate cannot be accepted."""
            return Run(scoped(run)).decide(accept, evidence)

        @server.tool()
        def finish_run(run: str) -> dict:
            """Finish after every planned component is present."""
            return Run(scoped(run)).finish()

        @server.tool()
        def open_studio(run: str) -> str:
            """Generate the local static inspector and return its file path."""
            return str(generate(Run(scoped(run))))

    server.run(transport="stdio")


if __name__ == "__main__":
    main()
