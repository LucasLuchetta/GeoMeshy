# V0.7 — physical eyelid displacement and explicit triangle budget

V12 is the unchanged reference. V13 introduces positive implicit skin displacement following the upper and lower orbital contours and the eyeball front hemisphere, tapered at the canthi. It precedes the matching aperture carve and creates no separate lid mesh. V14 is an independent candidate using grid resolution 56, eye subdivision 3, and a hard 20,000 triangle limit across the head and both eyes. Older recipes keep subdivision 4 and no budget.

```sh
python -m unittest discover -s tests -v
python -m sculpt_runtime recipes/head_v12.json --out outputs/head_v12
python -m sculpt_runtime recipes/head_v13.json --out outputs/head_v13
python -m sculpt_runtime recipes/head_v14.json --out outputs/head_v14
```

Three new isolated tests passed in a local reconstruction of the new eyelid and budget modules using the existing lid_arc implementation. The complete repository suite, integrated renders, actual V13/V14 triangle counts and GLB reload have not been executed here. V14's target is a gate, not an observed count.

Review clay and painted front/three-quarter/profile renders at equal scale. Check whether lid displacement is visible in clay, whether the eye opening remains natural, whether eye/skin intersection or gaps are visible and whether the V14 silhouette or lips degrade. Check audit topology and UV roundtrip. A lower resolution is not animation-ready retopology. No artistic approval, self-intersection validation, game-engine import or Rust port is claimed.
