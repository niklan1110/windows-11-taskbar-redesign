pass

Owner confirmed 2026-12-05: every open decision in `_shared/constraints.md` is resolved (packaging/signing picked: unsigned NSIS + portable with published SHA-256 `CHECKSUMS.txt`, Azure Trusted Signing as the named fast-follow), and the update path is safe — download is SHA-256-verified against the release's `CHECKSUMS.txt` before any install is offered (mismatch → delete + error), with the threat model documented in `architecture.md` §3.5.

Owner also approved the proposed later stages 05–10 into `stages/` and ordered the stage 04 scaffold to begin.
