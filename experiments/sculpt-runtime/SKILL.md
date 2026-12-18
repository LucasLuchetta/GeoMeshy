---
name: geomeshy-sculpt-runtime
description: Sculpt actual 3D assets with the portable Python runtime and verify geometry, texture portability and visual gates.
---
# Sculpting procedure

Read README, EYELIDS_V07.md and recipes/head_v12.json (baseline), then evaluate head_v13 and head_v14. Run the Python code using the listed dependencies. Save baseline recipes and renders. Use only clay, carve, brush, smooth and aperture operations, with +Y up and +Z front. Aperture width and upper/lower radii, depth and tilt are independent parameters; add orbital support before carving. Change one anatomical region at a time and compare real front, three-quarter and profile renders. Never use generated images as evidence of 3D quality. Run all unit tests and inspect audit.json. Verify GLB texture roundtrip and inspect the actual output. Closed surface does not prove absence of self-intersection or good animation topology. Do not approve a face based solely on topology, triangle count or shading. Require visual approval before moving to hair/hands/armor; preserve earlier checkpoints. This is not an installed plugin or native Rust runtime.

Use the eyelid operation before its matching aperture to sculpt globe-conforming ridges. For budgeted variants set eye_subdivisions and triangle_budget; builds exceeding the limit fail before exporting meshes. Do not mistake a coarser sampling grid for retopology or visually approved simplification.
