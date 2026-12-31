# Data card: EVAL-ID seed tasks

Version 0.1, 31 December 2026. NeuGI, Jakarta.

## Summary

30 public seed tasks for evaluating small language models on Indonesian
office work across three registers: formal Indonesian (`formal_id`, 10
tasks), informal Jakarta Indonesian (`jaksel`, 10 tasks), and
Indonesian-English code-switching (`code_switch_id_en`, 10 tasks). Nine
categories appear in every register: summarize, draft letter or chat,
arithmetic (invoice, stock), extract fields, schedule, search a supplied
document, extract a table, refusal boundary (do not invent a password or a
phone number that is not in the document), and rewrite across registers.
Arithmetic appears twice per register, invoice and stock, for 6 of 30 tasks.
The other eight categories appear 3 times each. Verified by
`python3 run_eval.py check data/seed_tasks.jsonl` on 31 Dec 2026.

## Provenance

Every task is synthetic data authored by NeuGI on 31 Dec 2026, recorded in
each row's `source` field as `authored_synthetic_neugi_20261231`. Two tasks
(`id-formal-ringkas-01`, `id-formal-surat-02`) reuse the exact prompts of the
SMAR Atom bench of 30 Dec 2026, noted in their `source` fields, so the two
proven Atom outputs in `results/` score against the same wording they were
produced from.

No customer data. No personal data. No scraped text. Names, businesses, and
figures in prompts (Toko Berkah, Ibu Sari, Dina, Budi, the cooperative) are
invented. No audio is included in this package. The ASR track in
`PROTOCOL.md` section 5 requires written speaker consent before any audio
enters a public set, and no such set exists yet.

## Schema

One JSON object per line in `data/seed_tasks.jsonl`:

| Field | Meaning |
|---|---|
| `id` | Stable task id, register prefix plus category plus number |
| `track` | `text` in this seed. `asr` is specified in PROTOCOL.md section 5, not shipped |
| `register` | `formal_id`, `jaksel`, or `code_switch_id_en` |
| `category` | One of the nine categories above |
| `prompt` | The task as given to the model, in the register being tested |
| `expected.must_include` | Strings that must appear, case-insensitive |
| `expected.must_not_include` | Strings that must not appear, where present |
| `expected.numeric` | Expected values with units. Indonesian separators understood by the scorer |
| `expected.max_words` | Word limit for the output |
| `source` | Provenance string, see above |

Predictions are one JSON object per line: `id`, `output`, plus optional
`latency_s`, `decode_tok_s`, `rss_mb`.

## Intended use

- Development floor check for small offline Indonesian models: does the
  model keep the decision and the date, total the invoice, refuse to invent
  secrets, and answer in the register the user wrote in?
- Regression check across model versions on a frozen manifest, with
  completeness reported next to score.
- Template for the held-out reserve set and the consented ASR set.

## Not intended use

- Not a leaderboard. Thirty public tasks can be memorized. The scored number
  comes from the held-out reserve set, which does not exist yet.
- Not a quality judgment on its own. The automatic scorer is a floor check;
  blind human adjudication is the headline when the two disagree
  (PROTOCOL.md section 6).
- Not evidence about speech. This package contains no audio and no new ASR
  run. ASR numbers in `BASELINES.md` are prior measured results on their own
  named manifests.

## License proposal

Apache License 2.0 for the seed tasks, scorer, and documents in this package,
full text in `LICENSE`. Status: proposed by the package authors, final
license call sits with the release gate (Oto verdict, Rangga gate for model
weights, PROTOCOL.md section 8). Model weights are not in this package and
carry their own licenses: SMAR Zero Apache 2.0, Whisper tiny MIT, TinyASR
GPL-3.0 benchmark only and never bundled.

## Limitations, stated plainly

1. Small. 30 tasks, one prompt per category per register. A single task
   swing moves a register score by 10 points.
2. String matching is brittle. A correct answer in unexpected wording can
   fail `must_include`; a keyword-stuffed non-answer can pass. That is why
   human adjudication exists in the protocol.
3. Jaksel coverage is Jakarta-centric. Other regional informal registers
   (Surabaya, Medan, Makassar) are not represented.
4. No speech, no noise, no phone microphone. The conditions where office
   dictation actually breaks are specified but unmeasured.
5. Authored by the same lab that builds the candidate model. The two proven
   Atom prompts predate the seed, and failures are published verbatim, but
   independent task authorship is a real gap until external contributors
   add tasks.

## Maintenance

Owner: Reto (technical), Leto (coordination), Oto (verdict). Expiry for the
first full baseline run and reserve set: January 2027, Month 1 milestone.
Changes to seed tasks require a new manifest hash in `MANIFEST.sha256` and a
note in `PROTOCOL.md`; scores across different manifest hashes are not
comparable.
