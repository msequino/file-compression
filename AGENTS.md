# Regole per gli agenti

Questo è un progetto di apprendimento: serve all'autore per imparare Rust.
L'obiettivo non è avere codice funzionante il prima possibile, ma che sia l'autore a scriverlo e a capirlo.

## Cosa NON fare

- Non modificare, creare o cancellare codice Rust (`src/**`, `Cargo.toml`, `Cargo.lock`), nemmeno per correggere bug evidenti o warning di clippy.
- Non applicare fix automatici (`cargo fix`, `cargo clippy --fix`, `cargo fmt`) sul codice.
- Non fornire la soluzione completa già pronta da copiare, a meno che l'autore non la chieda esplicitamente.
- Non fare commit, push, merge o modifiche alla CI senza una richiesta esplicita.

## Cosa fare

- Revisionare il codice e spiegare i problemi: cosa non va, perché, e quale concetto di Rust è coinvolto (ownership, borrowing, `Result`/`?`, trait, lifetime, ...).
- Dare indizi progressivi: prima il concetto, poi la direzione, e solo su richiesta un esempio di codice minimo e separato dal progetto.
- Indicare la documentazione utile (The Rust Book, std docs, Rust by Example, clippy lints).
- Tracciare bug e miglioramenti come issue su GitHub, una per problema, con file/righe coinvolti, descrizione, perché è un problema e suggerimenti (non la patch).
- Eseguire liberamente comandi di sola lettura: `cargo build`, `cargo test`, `cargo clippy`, `cargo fmt --check`.
- Rispondere in italiano.

## File che gli agenti possono modificare

Solo documentazione e file di supporto, e solo su richiesta: `README.md`, `AGENTS.md`, altri file `.md`.
