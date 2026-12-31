# Publish handoff, Rust rewrite, 31 Dec 2026

Public repo: https://github.com/neugi-lab/eval-id
Website: https://neugi.com

This package replaces the Python scorer with a Rust crate, standard
library only, zero dependencies. There must be no `.py` file in the
public repository after publish.

## Browser publish steps for the parent agent

Connector GitHub write is expected to return 403 for neugi-lab, so use
the logged-in GitHub browser session for the NeuGI account.

1. Upload `eval-id-rust.tar.gz`, extract at the repository root with a
   temporary GitHub Actions workflow, then delete the tarball and the
   workflow from the tree. The tarball root is the repository root.
2. Delete `run_eval.py` from the repository if it is still present.
   Verify the final tree contains `Cargo.toml`, `src/main.rs`,
   `reproduce.sh`, `data/seed_tasks.jsonl`, and no `.py` file anywhere.
3. Commit message: `Rewrite scorer in Rust, stdlib only, no Python`
4. Repository website stays https://neugi.com. Topics stay indonesia,
   evaluation, ai-agent, local-first. Add rust if the topic field allows.
5. Verify the README renders: NeuGI EVAL-ID heading, Rust badges,
   cargo commands, 1 PASS, 1 FAIL, 28 MISSING, founder footer with
   July 2025 and no day, link to neugi.com.
6. From a fresh clone run `bash reproduce.sh`: cargo test 4 passed,
   schema OK 30 tasks, TOTAL 1/30, manifest hashes OK.

License is Apache-2.0 across Cargo.toml, README frontmatter,
DATA-CARD.md, and LICENSE. No model weights are in this package.
