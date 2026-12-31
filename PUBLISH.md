# Publish status and handoff, 31 Dec 2026

This package is publish-ready. It is not published yet. Two routes were
attempted from the agent VM on 31 Dec 2026 and both are blocked by connector
scope, not by package content:

1. Hugging Face dataset `neugi-com/eval-id`: does not exist yet
   (`GET /api/datasets/neugi-com/eval-id` returned HTTP 404, repository not
   found). The registered HF connector is read-only: its helper issues GET
   requests only, and its connector doc states it cannot upload files or
   create repos.
2. GitHub repository `neugi-lab/eval-id`: creation attempted twice through
   the GitHub connector, once per linked account (ragetalamus-agent and
   atharia-agi), approval granted both times. Both failed with
   `POST https://api.github.com/orgs/neugi-lab/repos: 404 Not Found`, which
   means neither identity can create repositories in the neugi-lab
   organization through the installed GitHub App. Creating the repo under a
   personal account was rejected on purpose: wrong brand, wrong owner.

## Route A, preferred: Hugging Face dataset, parent browser task

1. Sign in to huggingface.co as the neugi-com organization owner.
2. New dataset, owner `neugi-com`, name `eval-id`, license Apache 2.0,
   visibility public.
3. Upload every file from `eval-publik/` preserving paths, including
   `data/seed_tasks.jsonl` and `results/sample_predictions_atom_proven.jsonl`.
   `README.md` already carries the dataset card frontmatter (language id/en,
   license apache-2.0, tags). `PUBLISH.md` may be uploaded or dropped; if
   dropped, regenerate `MANIFEST.sha256` without it before upload.
4. After upload, verify: dataset page renders the card, file list matches
   `MANIFEST.sha256`, and `data/seed_tasks.jsonl` SHA-256 equals
   `b0324fcca1723a8810121213653b170d094bdf13b36b020f7711def1e102e686`.

## Route B: GitHub repository, parent browser task

1. Sign in to github.com with an identity that can create repositories in
   the `neugi-lab` organization.
2. New public repository `neugi-lab/eval-id`, no auto-init README, no
   license template (the package carries its own `LICENSE`).
3. Upload the contents of `eval-publik/` preserving paths, commit message:
   `EVAL-ID v0.1: 30-task Indonesian office eval seed, scorer, baselines, failure cases`.
4. Verify `bash reproduce.sh` from a fresh clone: schema OK, 1 PASS,
   1 FAIL, 28 MISSING, all hashes OK.

## Gate note

License in this package is Apache 2.0 as proposed in DATA-CARD.md. Final
license call sits with the release gate: Oto verdict, Rangga gate for model
weights (no weights are in this package). Do not publish under a different
license without updating README frontmatter, DATA-CARD.md, and LICENSE
together.
