# Failure cases, verbatim

Failures are published next to scores in this project, starting with our own
model. Outputs below are copied character for character from
`results/sample_predictions_atom_proven.jsonl`. Nothing is cleaned up,
re-punctuated, or re-run for a better take.

## F1. SMAR Atom, draft letter: FAIL

- Task: `id-formal-surat-02`, register `formal_id`, category `draft_letter`
- Prompt, verbatim:

> Buat draf surat singkat Bahasa Indonesia dari Toko Berkah kepada pimpinan koperasi: permohonan pembelian pupuk bersama pada Februari agar anggota memperoleh harga lebih murah. Maksimal 80 kata, langsung isi surat tanpa penjelasan.

- Output, verbatim:

> Bapak, saya mau beli pupuk bersama karena harga lebih murah. Surat saya singkat, maksimal 80 kata.

- Scorer verdict, 31 Dec 2026 run:
  `FAIL missing:toko berkah;missing:koperasi;missing:februari`
- Failure labels: missing element (sender Toko Berkah, recipient pimpinan
  koperasi, month Februari), wrong register (chat reply, not a formal
  letter), format break (no letter structure at all).
- Run conditions: SMAR Atom Q5_K_M GGUF, 580,781,920 bytes, SHA-256
  `162449ac507387d38091f2e883059ca36b8aa6973950be82287aa366af938c56`,
  llama.cpp local, 2 CPU threads, context 1024, temperature 0, Indonesian
  system prompt, median of 3 runs, 30 Dec 2026 bench. Decode 13.0 tok/s,
  prompt 71.3 tok/s, wall 4.68 s including load, peak RSS 746 MB. CPU proxy
  profile, not a physical phone, not inside an emulator.
- Human judgment at bench time, recorded before this package existed: "Weak:
  short reply, not a formal letter." The automatic scorer and the human
  judgment agree.

## The pass, for contrast

- Task: `id-formal-ringkas-01`, register `formal_id`, category `summarize`
- Prompt, verbatim:

> Ringkas teks berikut menjadi tiga poin Bahasa Indonesia: Rapat koperasi memutuskan iuran anggota naik Rp10.000 mulai Januari. Dana darurat dipisah dari kas operasional. Pembelian pupuk bersama dilakukan Februari agar harga lebih murah. Bendahara menyampaikan laporan keuangan tiap tanggal 5.

- Output, verbatim:

> 1. Rapat koperasi menaikkan iuran anggota ke Rp10.000 mulai Januari. 2. Dana darurat dipisahkan dari kas operasional. 3. Pembelian pupuk bersama dilakukan Februari.

- Scorer verdict: `PASS`. Decode 14.4 tok/s, prompt 67.1 tok/s, wall 5.95 s
  including load, peak RSS 748 MB, same run conditions as F1.
- Note the honest limit: the summary keeps three of the four source facts
  and drops the treasurer's report date (tanggal 5). The floor-check scorer
  passes it because the rubric only required the three kept elements. Human
  adjudication might score it lower. That gap between floor check and
  judgment is exactly why PROTOCOL.md section 6 exists.

## What is missing, which is also a result

The other 28 seed tasks report `MISSING` in the scorer output. No model has
been run on them for this package. MISSING means not run, never zero
quality. Any future table that fills these cells must publish the raw
outputs, the failure labels, the exact model file and hash, quantization,
runtime and version, thread count, context length, temperature, system
prompt verbatim, device or proxy label, and airplane-mode state, per
PROTOCOL.md section 3. A number without that row does not enter the table.

## ASR failure worth naming

Whisper tiny q5_1, the weights packaged as SWARAI ASR Nano, hallucinated on
20 of 20 pure-silence clips in the 31 Dec 2026 duel run (`[MUZI]` with
`-l id`, `you` with `-l auto`), and scored 54.72% WER on 75 human FLEURS
id_id clips. Example hypothesis, verbatim from the duel report:

> diisisi lain, kondisi yang tingin dan persaal juter-kolong normal dipanya negara…

An energy gate in front of the decoder is mandatory for this model in
production, and its honest label is English and code-switch commands, not
Indonesian dictation. Full numbers in `BASELINES.md`.
