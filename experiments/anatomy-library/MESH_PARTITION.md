# Reference mesh partitioning

The experimental partitioner accepts a local, single-node, single-primitive indexed GLB and a NumPy NPZ file containing one Unicode `face_region` label per source triangle. It creates named mesh nodes that reference the original position, normal and UV buffers and material; only index buffers are appended. The original node transform is retained.

```sh
python -m anatomy_runtime.mesh_partition local/reference.glb local/atlas.npz local/regions.glb
```

The user must supply face annotations in original index order. Spatial cuts of dressed figures are approximate surface patches, not closed detachable garments. Indexed connectivity islands are not reliable semantic regions. This tool does not remove overlapping clothing, reconstruct occluded anatomy, retopologize, rig, or create independent UV atlases. The source asset and derived atlas stay local until redistribution rights are established. Multi-node assets, compressed primitives, skeletal skinning and morph targets are not supported.

The reference workflow is: inspect source -> assign face regions -> preserve original UV/material -> compare silhouette and surface geometry -> reconstruct and independently validate reusable anatomical or garment meshes.
