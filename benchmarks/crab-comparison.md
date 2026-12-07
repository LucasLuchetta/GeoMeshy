# benchmark do crab: Python, Rust e Forma

## versões e método

- Python da `main` do GeoMeshy no commit `7934ab706d1f6f9fbc1740a15ad37545ab9567af` (Python 3.14.3, NumPy 2.4.6).
- Rhai/Rust da branch `feat/rust-foundation`, binário MSVC em modo release.
- Forma `forma-3d` 0.4.6 via WASM/npm. O script Forma é uma versão equivalente escrita para esta comparação, não um modelo fornecido pelo repositório Forma.
- Cada amostra: 3 aquecimentos e 9 medições, sem renderização ou exportação no cronômetro. Foram feitas quatro execuções por engine, uma de cada vez; a tabela usa a mediana das medianas por execução.
- Python mede carregamento dos módulos do crab mais `build()`. Rust mede `load_model()` (leitura, imports, engine Rhai, compilação e construção). Forma mede `evalPipe()` com o módulo WASM em cache (criação da sessão, parse e avaliação). Os limites não são idênticos.
- As contagens de tokens cobrem todos os quatro arquivos importados de cada modelo, incluindo comentários, e o arquivo único Forma. São contagens de código-fonte BPE, não uso de tokens de um modelo de IA.

## resultados

| Implementação | Mediana agregada | Faixa das medianas por rodada | Partes | Triângulos |
|---|---:|---:|---:|---:|
| Python da `main` | 31,334 ms | 30,778–32,715 ms | 42 | 3.396 |
| Rhai/Rust | 16,368 ms | 10,188–23,487 ms | 42 | 3.396 |
| Forma 0.4.6 WASM | 17,864 ms | 17,314–20,319 ms | 33 | 6.956 |

As rodadas de Rust formaram dois grupos de tempos (cerca de 10,2 ms e 22–23 ms); por isso a diferença de 8,4% entre as medianas agregadas de Rust e Forma não é uma vitória de desempenho conclusiva. Rust ficou consistentemente abaixo de Python neste conjunto de medições. Forma gerou quase o dobro de triângulos e não tem as mesmas dimensões, então o trabalho geométrico não está normalizado entre esses dois modelos.

| Codificação | Python | Rhai/Rust | Forma |
|---|---:|---:|---:|
| `o200k_base` | 6.475 | 6.603 | 2.551 |
| `cl100k_base` | 6.484 | 6.631 | 2.550 |

Python e Rust produzem as mesmas contagens de geometria e dimensões para o crab. O Rhai tem aproximadamente 2% mais tokens-fonte que o Python; isso não mede qualidade, e inclui comentários de histórico nas iterações. O arquivo Forma é menor, mas usa uma representação geométrica diferente.

## arquivos gerados

- Python: `out/crab-python-main/iter_04_glow.png`, `.glb` e `.json`.
- Rust: `out/crab-rust/iter_04_glow.png`, `.glb` e `.json`.
- Forma: `out/crab-forma-main/crab-front.png` e `crab.glb`.

## comandos de benchmark

- Python: `node benchmarks/bench_crab_python_main.mjs <python.exe>` (extrai o estado da `main` para `out/python-main`).
- Rust: `target/x86_64-pc-windows-msvc/release/bench_models.exe examples/crab/iter_04_glow.rhai`.
- Forma: `node benchmarks/forma/bench_crab_main.mjs`.
- Tokens: `node benchmarks/count_tokens.mjs <arquivos do modelo>`.
