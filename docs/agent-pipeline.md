# GeoForge agent pipeline

The geometry engine remains Python, NumPy and Pillow. A coding agent authors
trusted Python; the tools measure and manage revisions. No dedicated AI API,
image generator, Blender or GPU is required for geometry.

## Local workflow

```bash
pip install -e .
geoforge-run runs/robot init examples/robot_arm/plan.json
geoforge-run runs/robot candidate examples/robot_arm/robot.py
geoforge-run runs/robot status
geoforge-run runs/robot studio
```

Open runs/robot/studio.html and inspect the candidate. If it meets the visual
goal, run:

```bash
geoforge-run runs/robot accept "Front and side: proportions and attachment checked"
geoforge-run runs/robot finish
```

For an incremental build use the same plan and candidate files with a subset
of the planned named parts. The parent must appear before a child. Use
phase-appropriate EXPECT ranges. After the first accepted revision, supply
`--change arm` (repeat for each intentionally changed or added part) and
`--remove name` for explicit removals. Reject a failed or visually poor candidate
using `geoforge-run runs/robot reject "reason"`. The accepted revision stays
unchanged. The final plan must be complete. The run records candidate artifacts,
source snapshots, decisions and evidence; imported modules are not snapshotted.
A stale .lock can be removed manually only after verifying no active writer.
Anchor coordinates are planning metadata. Optional max_gap_m rejects parts whose bounding boxes are too far apart; it is a lower-bound test, not exact contact.

## Reference diagnostics

```bash
python -m meshcraft.critic reference_mask.png candidate_mask.png --view front
```

Supply aligned binary masks (white foreground, black background; same
resolution). Optional `--landmarks landmarks.json` uses {"reference":
{"eye":[0.4,0.3]}, "candidate":{"eye":[0.42,0.3]}} with coordinates normalized
to the image. The report includes IoU, missing/extra coverage, landmark
distances and structured issues. Alignment, segmentation and artistic review
remain the caller's responsibility.

## Game assets

See examples/robot_arm/robot.py for named PBR material factors (linear color
multipliers), parent-child pivots in model/world rest coordinates and rigid
rotation tracks ([seconds, degrees]). GLB contains the hierarchy and animation;
the orbit viewer plays its first clip. Optional build_lods() returns a mapping
of numeric levels to meshes; build_collision() returns a collision proxy mesh.
They export separate GLBs. LODs are authored, not automatically simplified;
the demo includes a hand-authored simplified LOD. No skeletal
deformation, UV generator or physics simulation is included.

## Local agent integration

```bash
pip install -e ".[mcp]"
geoforge-mcp --workspace /absolute/path/to/workspace
```

Configure the agent's MCP client to run the command with stdio transport.
By default the server exposes read-only run status and inspection. Add
`--allow-build` only for a trusted local workspace to enable run initialization,
candidate builds, decisions, finalization and Studio generation. MCP paths are
workspace-relative. This is not a sandbox; Python runs with your user permissions.
Never execute untrusted source or expose this as a public service.

## Verification

```bash
python -m unittest discover -s tests -v
python -m meshcraft build examples/robot_arm/robot.py
```

Check the GLB in a glTF viewer and Godot before claiming engine compatibility.
The static Studio uses saved files; the orbit viewer requires its Three.js CDN.
