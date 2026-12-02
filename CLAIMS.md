# CLAIMS — trit-puzzle (`feat/hardening`)

| Claim | Beleg-Pfad | Status |
| :--- | :--- | :--- |
| Balanced Ternary 9-Trit ALU & exhaustive 27/27 full-adder truth table | `src/lib.rs` (`cargo test`: 10/10) | OK |
| `ratatui` TUI builds cleanly (`--release`, `clippy -D warnings`) | `src/main.rs` | OK |
| GIF Demo via `vhs` | `README.md` | ABGESCHWÄCHT *(nicht gerendert — `vhs` nicht auf Host installiert)* |
