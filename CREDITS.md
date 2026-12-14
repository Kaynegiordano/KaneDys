# Crédits & Licences

Le code source de **KaneDys** est publié sous licence **GNU GPL v3** (voir [LICENSE](LICENSE)).

KaneDys s'appuie sur les ressources libres suivantes (chacune conservant sa licence d'origine) :

- **Lexique 3.83** — Boris New, Christophe Pallier et coll., [lexique.org](http://www.lexique.org). Licence **CC BY-SA 4.0**.
  Mots, prononciations, fréquences, analyses des verbes et syllabes (`src-tauri/data/lexique.tsv`).
- **Verbiste** — Pierre Sarrazin, [sarrazip.com/dev/verbiste.html](http://sarrazip.com/dev/verbiste.html). Licence **GPL**.
  Modèles de conjugaison (`src-tauri/data/conj.tsv`).
- **Grammalecte 2.3.0** — [grammalecte.net](https://grammalecte.net). Licence **GPL 3**.
  Analyse grammaticale de toute la phrase (accords dans le groupe nominal, conjugaison, participes passés, confusions). Embarqué directement dans l'installeur Windows autonome (empreinte SHA-256 vérifiée).
- **Python 3.12 Embeddable (Windows x64)** — Python Software Foundation, [python.org](https://www.python.org). Licence **PSF License 2.0**.
  Interpréteur minimal embarqué dans l'installeur autonome pour exécuter Grammalecte hors-ligne sans installation préalable de Python.
- **Tatoeba** — phrases françaises des contributeurs de [tatoeba.org](https://tatoeba.org). Licence **CC BY 2.0 FR**.
  Modèle de contexte « mots qui vont ensemble » (`src-tauri/data/bigrams.tsv`) et phrases du banc d'essai (`src-tauri/data/phrases-test.txt`).
  Source : export `fra_sentences.tsv.bz2` du 19 octobre 2026 (sha256 `b49a8777f4be14ba765eb591b7f4136b684e9d5a88a3b0280ebcf172e1f6326`).
- **Pictogrammes ARASAAC** — auteur : Sergio Palao. Origine : ARASAAC ([arasaac.org](https://arasaac.org)).
  Propriété : Gouvernement d'Aragon (Espagne). Licence **CC BY-NC-SA 4.0 (usage non commercial uniquement)**.
  Correspondance mots / pictogrammes et images des mots courants (`src-tauri/data/pictos.tsv`, `pictos.bin`).
- **OpenDyslexic** — Abbie Gonzalez, [opendyslexic.org](https://opendyslexic.org). Licence **SIL Open Font License 1.1** (`src/fonts/OFL.txt`).
- **Outfit** — Rodrigo Fuenzalida. Licence **SIL Open Font License 1.1** (`src/fonts/outfit-*.woff2`).

## Grandes listes de mots

- `src-tauri/data/francais-rare.txt` : formes françaises rares tirées du dictionnaire de Grammalecte (Dicollecte, licence **MPL 2.0**), absentes de Lexique 3.
- `src-tauri/data/anglais.txt` : mots anglais tirés du dictionnaire orthographique de Vim (`en.utf-8.spl`, d'après les listes libres OpenOffice / SCOWL), extraits par `tools/anglais-depuis-vim.py`.

## Régénération des données

`npm run index`, `npm run conj`, `npm run bigrams` (après `npm run index`), puis `node tools/build-pictos.mjs` et `python -I tools/fetch-pictos.py` (voir l'en-tête de chaque script dans `tools/`).
Pour préparer le runtime hors-ligne embarqué : `powershell -ExecutionPolicy Bypass -File tools/prepare-runtime.ps1`.
