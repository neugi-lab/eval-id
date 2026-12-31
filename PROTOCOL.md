# EVAL-ID: public Indonesian office-task evaluation

**NeuGI, Jakarta. Protocol v0.1, 31 December 2026. Status: protocol and
30-task public seed published internally, full baseline run not yet
executed. Nothing in the results table is estimated.**

Private Indonesian AI lives or dies on one question: can it do the
office work, in the language the office actually speaks, on the cheap
laptop already on the desk? Formal Indonesian is only a third of that
language. The rest is informal Jakarta Indonesian (Jaksel: "literally",
"which is", "basically", "dong", "sih") and Indonesian-English
code-switching, the register of invoices, supplier chats, and standups.
EVAL-ID measures all three, offline, against named baselines, with
failures published next to the scores.

## 1. What is in this package

| File | What it is |
|---|---|
| `EVAL-ID.md` | This protocol |
| `seed_tasks.jsonl` | 30 public seed tasks, 10 per register, SHA-256 `b0324fcca1723a8810121213653b170d094bdf13b36b020f7711def1e102e686` |
| `run_eval.py` | Scorer, Python standard library only, no downloads, no network. SHA-256 `56b21a44bdf5ab993d666e592bfd63992e074bb4a9bb870c9f913a237f2be5a1` |
| `sample_predictions_atom_proven.jsonl` | Two verbatim SMAR Atom outputs from the 30 Dec 2026 bench, scorer smoke test only |

Run it:

```bash
python3 run_eval.py check seed_tasks.jsonl
python3 run_eval.py score seed_tasks.jsonl predictions.jsonl
python3 run_eval.py wer references.jsonl hypotheses.jsonl
```

Verified 31 Dec 2026: schema check passes (30 tasks, 10 formal_id,
10 jaksel, 10 code_switch_id_en). Scoring the two proven Atom outputs
gives ringkas PASS and surat FAIL (missing sender, recipient, and
month), which matches the recorded human judgment of that bench. The
other 28 tasks report MISSING. Missing means not run, never zero
quality, and any published table must show completeness next to score.

## 2. Task design

Nine office categories, each present in every register: summarize,
draft letter or chat, arithmetic (invoice, stock), extract fields,
schedule, search a supplied document, extract a table, refusal
boundary (do not invent a password or a phone number that is not in
the document), and rewrite across registers.

Every task is authored synthetic data by NeuGI, dated 31 Dec 2026, in
the `source` field. No customer data, no personal data, no scraped
text. Names and businesses in prompts are invented. Proposed license
for the public release: Apache 2.0, final license call with the
release gate in section 8.

Schema per task: `id`, `track` (`text` now, `asr` in section 5),
`register`, `category`, `prompt`, `expected` (`must_include`,
`must_not_include`, `numeric` values with units, `max_words`), and
`source`. Predictions are one JSON object per line: `id`, `output`,
plus optional `latency_s`, `decode_tok_s`, `rss_mb`.

The seed is a floor, not the exam. A 30-task public set can be gamed
by memorizing it, so the scored release adds a held-out reserve set,
authored the same way, kept private until each scoring round closes,
then rotated into the public set. Public seed for development,
held-out reserve for the number that goes in a grant report. Same
categories, same registers, same scorer.

## 3. Systems under test and baselines

| System | Role | Honest label |
|---|---|---|
| SMAR Atom Q5_K_M, 580.8 MB GGUF | NeuGI candidate, text track | Not yet published, publish gate Rangga. See `../smar/MODEL-CARD-ATOM.md` |
| SMAR Zero 8B, Apache 2.0, Hugging Face `neugi-com/smar-zero` | NeuGI large baseline, text track | Research checkpoint, not a final release |
| TinyASR, about 33.5 MB | ASR baseline | External model, GPL-3.0, benchmark only, never bundled or shipped in NeuGI products |
| SWARAI ASR Nano, Whisper tiny q5_1 ggml, 30.66 MiB | ASR baseline | NeuGI packaging of OpenAI Whisper tiny weights (MIT). NeuGI did not train those weights and does not claim them |
| Whisper-small | Historical ASR reference | Measured Nov 2026 on FLEURS Indonesian, section 7 |

No baseline is downloaded for this protocol document. Each scoring
round records exact model file, SHA-256, quantization, runtime and
version, thread count, context length, temperature (0 for text),
system prompt verbatim, device or proxy label, and airplane-mode
state. A number without that row does not enter the table.

## 4. Text track protocol

1. Freeze the manifest: task file SHA-256 recorded before the run.
2. Temperature 0, fixed system prompt in Indonesian, context 1024
   unless the task needs more, stated per run.
3. Three runs per task on the reference profile (2 CPU threads, the
   Atom bench profile), median reported, all three raw outputs kept.
4. Score with `run_eval.py`: a task passes only if every required
   element is present, no forbidden element appears, every expected
   number appears (Indonesian thousand separators understood, so
   Rp1.076.530 parses as 1076530), and the word limit holds.
5. Report per register and per category, never one blended number
   alone. Jaksel and code-switch scores are the point of this eval.
6. Publish failure cases verbatim with a failure label: missing
   element, wrong number, wrong register, format break, invented
   fact, refusal failure.

The automatic scorer is a floor check. It cannot judge whether a
letter sounds like a letter. Section 6 adds human adjudication on top,
and the human score is the headline when the two disagree.

## 5. ASR track protocol

Speech is where cheap-device Indonesian AI earns its keep: staff who
type slowly dictate invoices and letters. The ASR track measures
that, and it is also where our current evidence is thinnest, stated
plainly in section 7.

- Manifest fields per utterance: `id`, `register`, `condition`
  (clean, numbers, silence, noisy, code-switch), reference `text`,
  audio SHA-256, consent record id. No audio enters the public set
  without written consent from the speaker; consent templates are a
  grant milestone, not an afterthought.
- Metrics: corpus WER and CER on non-silence utterances, false-alarm
  rate on silence reported separately, real-time factor (RTF), peak
  RAM, model size. Numbers and currency are scored as their own
  condition, because "sepuluh ribu" versus "10.000" is where office
  dictation breaks.
- Conditions to add beyond clean read speech: Jaksel dictation,
  code-switched dictation, office noise, phone microphone at arm's
  length. None of these has a NeuGI number today.
- `run_eval.py wer` computes corpus WER from reference and hypothesis
  JSONL. Normalization is lowercase plus punctuation stripping,
  recorded here so reruns match. Inverse text normalization (spoken
  numbers to digits) is scored as a separate column, never folded
  silently into WER.

## 6. Human adjudication

Two annotators who speak the register being judged, blind to which
system produced which output, rate each text output pass or fail
against a one-line rubric per category (a letter must read as a
letter, a summary must keep the decision and the date). Disagreements
go to a third reader. Inter-annotator agreement is published with
the results. Annotator time is exactly what grant funding buys; the
protocol does not pretend volunteers will carry it.

## 7. Results that exist today, and only those

Every number below was measured before this document, on the manifest
named. Different manifests are not comparable and are never averaged.

### Text: SMAR Atom, 30 Dec 2026 bench

llama.cpp local, 2 CPU threads, context 1024, temperature 0,
Indonesian system prompt, 3 runs per task. CPU proxy profile, not a
physical phone, not inside an emulator.

| Task | Decode median | Prompt median | Wall median incl. load | Peak RSS | Outcome |
|---|---:|---:|---:|---:|---|
| Summarize cooperative document, 3 points | 14.4 tok/s | 67.1 tok/s | 5.95 s | 748 MB | Correct 3 points, verbatim in sample file |
| Draft letter, joint fertilizer purchase | 13.0 tok/s | 71.3 tok/s | 4.68 s | 746 MB | Weak: short reply, not a formal letter. Published as failure case |

Model file: `smar-atom-q5_k_m.gguf`, 580,781,920 bytes, SHA-256
`162449ac507387d38091f2e883059ca36b8aa6973950be82287aa366af938c56`.
Two tasks is a bench, not an eval. The full 30-task seed plus reserve
run against Atom, SMAR Zero, and baselines is the Month 1 grant
milestone.

Atom also passed its release gate on 3 Dec 2026 (BFCL v4 14.90%
against 14.68% for the merged BF16). That absolute BFCL number is
low and says tool calling is not Atom's strength today; it is in the
model card, not hidden.

### ASR: TinyASR and Whisper references

| System | Manifest | Result | Label |
|---|---|---|---|
| TinyASR | Internal 150-utterance FLEURS manifest (100 clean, 30 numbers, 20 silence) | 6.42% WER clean subset; 7.36% WER total non-silence; RTF 0.0363; RAM about 103 MB | External GPL-3.0 model, benchmark only, not bundled. Same-manifest rival Perkutut measured 11.22% WER, RTF 0.2098, RAM 1.61 GB |
| TinyASR | FLEURS id_id validation, 200 utterances | 4.01% WER raw, 3.74% with inverse text normalization, CER 1.57%, RTF 0.0391 | Different manifest from the row above. Perkutut on the same set: 8.19% raw WER |
| Whisper-small | FLEURS Indonesian test, Nov 2026 | 31.78% WER | Historical reference. Parakeet on the same set: 90.95% WER, English leakage in 30 of 100 clips |
| SWARAI ASR Nano (Whisper tiny q5_1) | Not yet run on a shared manifest | No WER claimed | Packaging public on Hugging Face, 30.66 MiB, SHA-256 `818710568da3ca15689e31a743197b520007872ff9576237bda97bd1b469c3d7` |

Read those rows the honest way: TinyASR leads on clean read
Indonesian, and nobody in this table has a Jaksel, code-switch, or
noisy-room number yet. That gap is the eval.

### Offline office tasks, emulator evidence

Four Indonesian office tasks completed with the network disabled on
an emulator profile equivalent to a cheap phone (Tinydroid Android
11, app without INTERNET permission, JS heap 9.5 MB): invoice total
Rp1,076,530, document summary, stock ending at 180 pieces worth
Rp2,250,000, letter drafted. Emulator evidence, labeled as such.
Physical-device validation is a funded milestone, not a claim today.

## 8. What is not proven, owner, expiry

| Problem | Solution | Owner | Expiry |
|---|---|---|---|
| Seed tasks exist, no full baseline run yet | Run Atom, SMAR Zero, TinyASR, Whisper tiny on frozen manifests, publish raw outputs and failures | Reto (technical), Leto (coordination) | January 2027, Month 1 grant milestone |
| No Jaksel, code-switch, or noisy ASR data with consent | Record consented dictation set with consent templates, score per condition | Reto with grant-funded annotators | Month 1 to 2 of grant |
| Human adjudication not staffed | Two blind annotators per register, agreement published | Leto | With first full run |
| Held-out reserve set not authored | Author reserve in same schema, rotate after each round | Reto | Before first scored round |
| Public release of this package not done | Release seed, scorer, and this protocol together, license confirmed | Oto verdict, Rangga gate for model weights | Before Sentient submit |

## 9. Outsider score

Self-score as a grant panel reader, 31 Dec 2026: **6.5/10.**
Protocol, schema, scorer, and seed are real and runnable today with
zero downloads, registers match how Indonesia actually talks, and
every existing number carries its manifest and its limits. It is not
yet evidence of quality: the full run, the reserve set, consented
speech data, and human adjudication are still ahead, and the one
letter task we have run on Atom failed in public. Score rises to
8/10 when the Month 1 table lands with failures included.

TURN-LOG: 31 Dec 2026, protocol v0.1 plus 30-task seed plus stdlib
scorer written and smoke-tested on proven Atom outputs (1 PASS,
1 FAIL, 28 MISSING). No downloads, no spending, no new model results
claimed.
