---
language:
  - id
  - en
license: apache-2.0
task_categories:
  - text-generation
tags:
  - indonesian
  - evaluation
  - office-tasks
  - code-switching
  - jaksel
  - offline-ai
pretty_name: EVAL-ID, Indonesian office-task evaluation
size_categories:
  - n<1K
---

# NeuGI EVAL-ID

By [NeuGI](https://neugi.com), Jakarta. Private Indonesian AI that lives in the office.

![Rust](https://img.shields.io/badge/Rust-stdlib_only-8df504) ![Dependencies](https://img.shields.io/badge/dependencies-0-8df504) ![License](https://img.shields.io/badge/license-Apache--2.0-8df504) ![Seed](https://img.shields.io/badge/seed-30_tasks_3_registers-8df504)

### Can a small model do Indonesian office work, in the Indonesian the office actually speaks?

Formal Indonesian is roughly a third of the working language. The rest is
informal Jakarta Indonesian, the register locals call Jaksel ("literally",
"which is", "basically", "dong", "sih"), and Indonesian-English code-switching.
That is the language of supplier chats, invoice threads, and standups. Most
public benchmarks test none of it.

EVAL-ID tests all three registers, offline, on office tasks: summarize a
cooperative meeting, draft a letter, total an invoice, count stock, extract a
deadline, refuse to invent a password that is not in the document. Thirty
public seed tasks, ten per register, nine categories in every register, one
scorer written in Rust, standard library only, zero dependencies. No
downloads, no network, no API key. If you can run `cargo`, you can run
this eval. There is no Python in this repository.

```bash
cargo run --release -- check data/seed_tasks.jsonl
cargo run --release -- score data/seed_tasks.jsonl results/sample_predictions_atom_proven.jsonl
# or: bash reproduce.sh
```

## What the seed run actually shows today

We publish the failure next to the pass, because that is the point.

The only model outputs in this package are two verbatim outputs from SMAR
Atom (Q5_K_M GGUF, 580,781,920 bytes), from a local bench on 30 December 2026:
llama.cpp, 2 CPU threads, context 1024, temperature 0, Indonesian system
prompt, median of 3 runs per task, CPU proxy profile, not a physical phone.

| Task | Result | Decode | Wall incl. load | Peak RSS |
|---|---|---:|---:|---:|
| `id-formal-ringkas-01`, summarize cooperative document | PASS | 14.4 tok/s | 5.95 s | 748 MB |
| `id-formal-surat-02`, draft letter, joint fertilizer purchase | FAIL, missing sender, recipient, and month | 13.0 tok/s | 4.68 s | 746 MB |
| The other 28 seed tasks | MISSING, not run | n/a | n/a | n/a |

Completeness is part of the score: **1 PASS, 1 FAIL, 28 MISSING out of 30.**
MISSING means not run. It never means zero quality, and no table from this
project may show a score without its completeness beside it. Two tasks is a
bench, not an eval. The full 30-task seed plus a held-out reserve set, run
against Atom, SMAR Zero, and named baselines with raw outputs published, is
the Month 1 milestone in `PROTOCOL.md` section 8.

The failed letter, verbatim, is in `FAILURE-CASES.md`. Atom answered a request
for a formal letter with a short chat reply. We keep it in the package
unchanged. A benchmark that hides its own model's worst output is marketing.

## Speech baselines, measured numbers only

Different manifests are not comparable and are never averaged. Full table,
manifests, and labels in `BASELINES.md`. The short version:

| System | Manifest | Measured result | Honest label |
|---|---|---|---|
| TinyASR, about 33.5 MB | Internal 150-utterance FLEURS manifest, 100 clean, 30 numbers, 20 silence | 6.42% WER clean, 7.36% WER total non-silence, RTF 0.0363, RAM about 103 MB, silence hallucination 0/20 | External model, GPL-3.0. Benchmark only. Never bundled or shipped in NeuGI products |
| Whisper tiny q5_1, 30.7 MiB, the weights packaged as SWARAI ASR Nano | 75 human FLEURS id_id test clips, 1,283 reference words, plus 20 silence clips, run 31 Dec 2026 | 54.72% WER (702/1,283) with `-l id`, CER 20.74%, silence hallucination 20/20 | NeuGI packaging of OpenAI Whisper tiny weights (MIT). NeuGI did not train those weights and does not claim them. Weak at human Indonesian dictation, stated plainly |
| SWARAI ASR (NeuGI fine-tune of Whisper large-v3) | In-domain narration n=225 and FLEURS id_id n=75, measured 1 Dec 2026 | 9.73% WER in-domain against 12.36% for base large-v3; 9.62% out-of-domain against 5.85% for base | NeuGI model, published on Hugging Face as `neugi-com/swarai-asr`. In-domain specialist, worse than its base outside that domain |

Read that table the honest way: a specialized Indonesian ASR model beats a
general multilingual tiny model on human Indonesian by roughly 8.5x on
comparable FLEURS speech, and nobody in this table has a Jaksel, code-switch,
or noisy-room number yet. That gap is why this eval exists.

## How scoring works

A text task passes only if every required element is present, no forbidden
element appears, every expected number appears (Indonesian thousand
separators understood, so Rp1.076.530 parses as 1076530), and the word limit
holds. That is a floor check. It cannot judge whether a letter sounds like a
letter, so the protocol adds blind human adjudication by two annotators who
speak the register being judged, with inter-annotator agreement published.
When the automatic score and the human score disagree, the human score is the
headline. See `PROTOCOL.md` sections 4 to 6.

The 30-task public seed is a floor, not the exam. A public set can be gamed
by memorizing it, so the scored release adds a held-out reserve set in the
same schema, kept private until each scoring round closes, then rotated into
the public set.

## Files

| File | What it is |
|---|---|
| `README.md` | This card |
| `PROTOCOL.md` | Full protocol v0.1, 31 Dec 2026: design, text and ASR tracks, adjudication, what is not proven |
| `DATA-CARD.md` | Provenance, schema, composition, license proposal, limitations |
| `BASELINES.md` | Every measured number we claim, with manifest and label, and numbers we excluded |
| `FAILURE-CASES.md` | Verbatim failures with labels, starting with our own model |
| `data/seed_tasks.jsonl` | 30 public seed tasks, 10 formal_id, 10 jaksel, 10 code_switch_id_en |
| `results/sample_predictions_atom_proven.jsonl` | Two verbatim Atom outputs, scorer smoke test only |
| `src/main.rs` | Scorer in Rust, standard library only, zero dependencies: `check`, `score`, `wer` |
| `Cargo.toml` | Crate manifest, Apache-2.0, no dependencies |
| `reproduce.sh` | One command: schema check, seed scoring, hash verification |
| `MANIFEST.sha256` | SHA-256 of every file in the package |
| `LICENSE` | Apache License 2.0, proposed for this release, see DATA-CARD |

## Who made this

NeuGI, Jakarta. A small AI research lab building private, offline Indonesian
AI for the cheap laptop already on the desk: data stays in the office, the
model speaks the register the office speaks. Related public work:
`neugi-com/smar-zero`, `neugi-com/swarai-asr`, `neugi-com/swarai-asr-nano` on
Hugging Face, and [neugi.com](https://neugi.com).

## What is not proven

| Problem | Solution | Owner | Expiry |
|---|---|---|---|
| Seed tasks exist, no full baseline run yet | Run Atom, SMAR Zero, TinyASR, Whisper tiny on frozen manifests, publish raw outputs and failures | NeuGI team | January 2027, Month 1 milestone |
| No Jaksel, code-switch, or noisy ASR data with consent | Record a consented dictation set with consent templates, score per condition | NeuGI team | Month 1 to 2 |
| Human adjudication not staffed | Two blind annotators per register, agreement published | NeuGI team | With first full run |
| Held-out reserve set not authored | Author reserve in the same schema, rotate after each round | NeuGI team | Before first scored round |
| Physical-device numbers do not exist yet | Validate on a real low-end Android phone, airplane mode, phone microphone | NeuGI team | Month 1 milestone |

Self-score as an outside reader, 31 Dec 2026: **7.0/10.** Protocol, schema,
Rust scorer, and seed are real and runnable today with zero dependencies, and every
number carries its manifest and its limits. It is not yet evidence of model
quality: the full run, the reserve set, consented speech data, and human
adjudication are still ahead, and the one letter task we ran on our own model
failed in public. The score rises when the Month 1 table lands with failures
included.

Part of the NeuGI ship ecosystem: private, local-first Indonesian AI
that runs on the hardware people already own. Data stays in the
building.

Built by NeuGI, Jakarta, since July 2025. Founder/CEO: Rangga Prayoga
Hermawan, rangga@neugi.com. More at [neugi.com](https://neugi.com).
Identity: NeuGI neon green `#8df504` on dark, spaceship family.
