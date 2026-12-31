# Baselines: measured numbers only

Every number in this file was measured before this package, on the manifest
named in its row. Different manifests are not comparable and are never
averaged. No full 30-task baseline run exists yet, and none is claimed here.
Numbers we could not source are listed at the bottom as excluded, with the
reason.

## Text track: SMAR Atom, 30 Dec 2026 bench

llama.cpp local, 2 CPU threads, context 1024, temperature 0, Indonesian
system prompt, 3 runs per task, median reported. CPU proxy profile, not a
physical phone, not inside an emulator. Model file `smar-atom-q5_k_m.gguf`,
580,781,920 bytes, SHA-256
`162449ac507387d38091f2e883059ca36b8aa6973950be82287aa366af938c56`.
SMAR Atom is not yet published; publish gate sits with Rangga.

| Task | Decode median | Prompt median | Wall median incl. load | Peak RSS | Outcome |
|---|---:|---:|---:|---:|---|
| Summarize cooperative document, 3 points (`id-formal-ringkas-01`) | 14.4 tok/s | 67.1 tok/s | 5.95 s | 748 MB | PASS, correct 3 points, verbatim in results file |
| Draft letter, joint fertilizer purchase (`id-formal-surat-02`) | 13.0 tok/s | 71.3 tok/s | 4.68 s | 746 MB | FAIL, short reply, not a formal letter, see FAILURE-CASES.md |
| Other 28 seed tasks | n/a | n/a | n/a | n/a | MISSING, not run |

Completeness: 2 of 30 tasks run, 1 PASS, 1 FAIL. Two tasks is a bench, not
an eval.

Atom also passed its release gate on 3 Dec 2026 (BFCL v4 14.90% against
14.68% for the merged BF16, Q5_K_M 580.8 MB). That absolute BFCL number is
low and says tool calling is not Atom's strength today. It stays in the open.

## ASR track: prior measured results, by manifest

| System | Manifest | Result | Label |
|---|---|---|---|
| TinyASR, about 33.5 MB | Internal 150-utterance FLEURS manifest: 100 clean, 30 numbers, 20 silence | 6.42% WER clean subset, 9.98% WER numbers subset, 7.36% WER total non-silence, CER 1.82%, silence hallucination 0/20, RTF 0.0363, RAM about 103 MB | External model, GPL-3.0, benchmark only, never bundled or shipped in NeuGI products. Same-manifest rival Perkutut measured 11.22% WER total, RTF 0.2098, RAM 1.61 GB, package 954 MB |
| TinyASR | FLEURS id_id validation, 200 utterances | 4.01% WER raw, 3.74% with inverse text normalization, CER 1.57%, RTF 0.0391 | Different manifest from the row above. Perkutut on the same set: 8.19% raw WER |
| Whisper tiny q5_1, 30.7 MiB, weights packaged as SWARAI ASR Nano | 75 human FLEURS id_id test clips, 1,283 reference words, 777.1 s speech, plus 20 silence clips of 3 s. whisper-cli local, 2 threads, beam 5, best-of 5, run 31 Dec 2026 | 54.72% WER (702/1,283) with `-l id`, CER 20.74%, silence hallucination 20/20, peak RSS 135 MB. With `-l auto`: 59.31% WER, CER 23.39%, silence 20/20 | NeuGI packaging of OpenAI Whisper tiny weights (MIT), file SHA-256 `818710568da3ca15689e31a743197b520007872ff9576237bda97bd1b469c3d7`. NeuGI did not train those weights. RTF from this run is excluded: VM contention inflated wall time |
| SWARAI ASR, NeuGI fine-tune of Whisper large-v3 | In-domain novel narration, 1 narrator, n=225, 6,117 words; FLEURS id_id test out-of-domain n=75, 1,299 words. Greedy decode, fp32, NVIDIA L4, normalized WER, measured fresh from the published checkpoint 1 Dec 2026 | In-domain 9.73% WER (595/6,117) against 12.36% (756/6,117) for base large-v3, a 2.63 point gain. Out-of-domain 9.62% (125/1,299) against 5.85% (76/1,299) for base, a 3.77 point loss | NeuGI model, public on Hugging Face as `neugi-com/swarai-asr`. In-domain specialist only: outside its training domain it is worse than its own base model, catastrophic forgetting, stated in its model card |
| Whisper-small | FLEURS Indonesian test, Nov 2026 | 31.78% WER | Historical reference. Parakeet on the same set: 90.95% WER, English leakage in 30 of 100 clips |

How to read this honestly:

- TinyASR leads on clean read Indonesian, and its license closes the door:
  GPL-3.0 means benchmark and target only, never a shipped component.
- Whisper tiny multilingual is weak on human Indonesian, about 8.5x the WER
  of TinyASR on comparable FLEURS speech, with different exact subsets. Its
  value is the MIT license and English or code-switch commands, behind an
  energy gate, because silence hallucinates 20 times out of 20 without one.
- SWARAI ASR proves a NeuGI fine-tune can beat its base in-domain
  (9.73% against 12.36%) and proves the opposite lesson out-of-domain
  (9.62% against 5.85%): narrow fine-tuning forgets. Its manifests differ
  from both rows above, so no ranking across rows is claimed.
- Nobody in this table has a Jaksel, code-switch, noisy-room, or
  phone-microphone number. That gap is the eval.

## Offline office tasks, emulator evidence

Four Indonesian office tasks completed with the network disabled on an
emulator profile equivalent to a cheap phone (Tinydroid Android 11, app
without INTERNET permission, JS heap 9.5 MB): invoice total Rp1,076,530,
document summary, stock ending at 180 pieces worth Rp2,250,000, letter
drafted. Emulator evidence, labeled as such. Physical-device validation is
a funded milestone, not a claim today.

## Excluded numbers, and why

| Candidate number | Status |
|---|---|
| Whisper tiny WER 31.82% Indonesian | Excluded as an Indonesian claim: that figure came from synthetic SWARAI audio, 6 voices, not human speech. The human FLEURS figure is 54.72% above |
| Whisper tiny RTF 0.749 / 0.948 from the 31 Dec 2026 duel | Excluded as an absolute claim: VM contention, load about 7.7, inflated wall time. WER, CER, and RSS from that run are valid |
| Any 30-task seed score for any model | Does not exist. Only 2 tasks have proven outputs. Inventing the other 28 is the one thing this package refuses to do |
