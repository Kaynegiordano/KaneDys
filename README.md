# KaneDys

**Aide à l'écriture et à la lecture en français pour Windows**, pensée pour les élèves dyslexiques / dysorthographiques (collège, lycée, primaire) et toute personne ayant besoin d'un accompagnement discret au quotidien.

Une petite barre flottante suit ce que tu écris **dans n'importe quelle application Windows** (Word, LibreOffice, Pronote, navigateur web, Bloc-notes…) et fonctionne **100 % hors-ligne**.

---

## Fonctionnalités

- **Prédiction phonétique de mots** : on écrit « comme on entend » (`mezon`, `fonetik`, `boku`), KaneDys propose `maison`, `phonétique`, `beaucoup`. Insertion rapide par **F1 à F6** ou d'un clic, avec **pictogrammes ARASAAC** et **lecture audio au survol** en option.
- **Correction automatique contextuelle & conjugaison** : corrige au fil de la frappe selon le sens de la phrase : accents, accords (`les chat`, `une grand maison`), conjugaison collège (présent, imparfait, futur, passé composé, passé simple, conditionnel, subjonctif après `il faut que`, sujets composés, auxiliaire `être`/`avoir`, formes régularisées comme `ils faisent`), homophones (`a / à`, `et / est`, `ces / c'est`, `ont / on`…), mots collés (`parceque`, `toutacou`), apostrophes oubliées (`quil`) et phonétique DYS. Un appui sur **Retour arrière** juste après annule immédiatement la correction.
- **Aide active à la conjugaison dans la barre** : en tapant un sujet suivi d'un infinitif (`nous faire`, `ils prendre`, `il faut que tu faire`), la barre propose directement les formes conjuguées du collège en `F1`–`F5`.
- **Grammaire avancée autonome (Grammalecte embarqué)** : l'installeur complet intègre Python Embeddable et Grammalecte 2.3.0 — **aucune installation préalable, fonctionne immédiatement hors-ligne**.
- **Fenêtre Lecture** (`Ctrl+Alt+R`) : lit à voix haute le texte sélectionné dans n'importe quelle application, avec **syllabes colorées**, police **OpenDyslexic**, espacements réglables, thèmes clair/crème/gris/sombre et **règle de lecture synchronisée** avec la voix.
- **Fenêtre Conjugaison** (`Ctrl+Alt+C`) : mode **temps du collège** par défaut (ou **tous les temps** en un clic), formes pronominales, terminaisons mises en couleur, **clic sur une forme pour la copier**, **lecture audio** de chaque conjugaison, recherche tolérante aux fautes et police **OpenDyslexic**.
- **Calculatrice parlante** (`Ctrl+Alt+K`) : couleurs distinctes pour chiffres et opérateurs, résultat écrit **en toutes lettres** et lu à voix haute, copie en un clic, épinglable au premier plan.
- **Réglages & Dictionnaire personnel** : interface dédiée accessible depuis la barre et la zone de notification pour ajuster tous les réglages et gérer ses mots personnels (prénoms, vocabulaire de cours…).
- **Respect total de la vie privée** : rien de ce que tu tapes n'est envoyé sur Internet. Les champs de mots de passe sont automatiquement ignorés.

---

## Téléchargement et installation (Windows 10 / 11)

Télécharge l'installeur complet autonome dans la [dernière release GitHub](https://github.com/Kaynegiordano/KaneDys/releases/latest) :

- **`KaneDys_1.1.0_x64-setup.exe`** *(recommandé)* — Installeur Windows en français, sans droits administrateur requis, **100 % autonome** (inclut Python Embeddable + Grammalecte 2.3.0 hors-ligne + raccourcis Bureau / Menu Démarrer + désinstalleur propre).
- **`KaneDys.exe`** — Version portable autonome (exécutable unique ; télécharge Grammalecte au premier lancement si Python est installé sur le PC).

WebView2 est requis (inclus par défaut dans Windows 11, installé automatiquement par le setup sur Windows 10 si absent).

### Mises à jour automatiques

KaneDys vérifie les nouvelles versions sur GitHub (30 secondes après le démarrage puis toutes les 6 heures). Lorsqu'une mise à jour est disponible, un bouton s'affiche dans la barre : un clic télécharge le binaire, vérifie son empreinte **SHA-256**, met à jour et redémarre.

---

## Raccourcis clavier

| Raccourci | Action |
| --- | --- |
| `Ctrl + Alt + L` | Afficher ou masquer la barre flottante |
| `F1` à `F6` | Choisir un mot proposé |
| `F7` | Appliquer la correction suggérée |
| `F8` | Ajouter un mot inconnu au dictionnaire personnel |
| `Retour arrière` | Annuler la dernière correction automatique |
| `Ctrl + Alt + R` | Lire le texte sélectionné (fenêtre Lecture) |
| `Ctrl + Alt + C` | Ouvrir la Conjugaison sur le dernier verbe tapé |
| `Ctrl + Alt + K` | Ouvrir la Calculatrice parlante |

---

## Développement et compilation

Prérequis : Node.js 20+, Rust (edition 2021), WebView2.

```powershell
# 1. Dépendances frontend
npm install

# 2. Télécharger et vérifier (SHA-256) Python Embeddable + Grammalecte 2.3.0
powershell -ExecutionPolicy Bypass -File tools/prepare-runtime.ps1

# 3. Lancer la suite de tests Rust (moteur linguistique + banc d'essai de phrases)
cd src-tauri
cargo test --release
cd ..

# 4. Construire l'application et l'installeur Windows autonome (NSIS)
npx tauri build
# -> src-tauri/target/release/KaneDys.exe
# -> src-tauri/target/release/bundle/nsis/KaneDys_1.1.0_x64-setup.exe
```

Pour régénérer les données linguistiques depuis les sources brutes :
```powershell
npm run index      # Lexique 3.83 -> src-tauri/data/lexique.tsv
npm run conj       # Verbiste -> src-tauri/data/conj.tsv
npm run bigrams    # Tatoeba -> src-tauri/data/bigrams.tsv, phrases-test.txt
```

---

## Licences et crédits

Code source sous licence **GNU GPL v3** ([LICENSE](LICENSE)).
Voir [CREDITS.md](CREDITS.md) pour le détail des ressources tierces (Lexique 3.83, Verbiste, Grammalecte, Python Embeddable, Tatoeba, OpenDyslexic, et pictogrammes ARASAAC sous licence CC BY-NC-SA — usage non commercial uniquement).
