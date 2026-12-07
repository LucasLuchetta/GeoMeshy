# Token-count experiment

Count the UTF-8 model sources with both OpenAI BPE encodings used by current
and older model families. These are exact tokenizer counts for the source text,
not estimates from file size and not usage billed for an LLM request.

The benchmark intentionally keeps its tokenizer out of the Rust runtime:

```powershell
npm install --no-save --package-lock=false js-tiktoken@1.0.21
node benchmarks/count_tokens.mjs
node benchmarks/count_tokens.mjs examples/robot_arm/robot_detail.geo examples/robot_arm/robot_detail.rhai
```

The script reports UTF-8 bytes and `cl100k_base` / `o200k_base` tokens per
file. Use the second command for a paired comparison. Keep the encoding name in
any published result because token counts are model-family specific.

The installed benchmark run on the detailed robot returned:

| File | Bytes | `cl100k_base` | `o200k_base` |
| --- | ---: | ---: | ---: |
| `robot_detail.geo` | 752 | 362 | 361 |
| `robot_detail.rhai` | 1,451 | 631 | 632 |
| `robot_detail.forma` | 1,689 | 824 | 819 |

The `.geo` source uses **42.9% fewer** `o200k_base` tokens than Rhai (271
fewer) and **55.9% fewer** than the Forma fixture (458 fewer) for this task.
The Forma fixture contains native bevel and PBR material declarations, while
the GeoMeshy/Rhai pair has toon style metadata; this is a source-size
comparison, not a claim of equal feature coverage. It measures source only;
prompts, retries and API usage are not included.

For actual generation-consumption benchmarks, also record the exact model,
prompt bytes, input/output token usage returned by its API, attempt count, and
the same success and quality checks. A source-file token count alone does not
measure how many tokens were spent producing it.
