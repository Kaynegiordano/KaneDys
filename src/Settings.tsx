import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./settings.css";

type FullSettings = {
  auto: number;
  audio: boolean;
  pictos: number;
  double_space: boolean;
  start_hidden: boolean;
  autostart: boolean;
  grammar_status: string;
  version: string;
  updater_available: boolean;
};

type UpdateInfo = {
  state: "available" | "uptodate" | "error" | "downloading";
  version: string;
  message: string;
  notes: string;
};

type Tab = "reglages" | "dictionnaire" | "guide";

const SHORTCUTS: [string, string][] = [
  ["Ctrl + Alt + L", "Afficher ou masquer la barre flottante"],
  ["F1 à F6", "Insérer l'un des mots proposés"],
  ["F7", "Appliquer la correction suggérée"],
  ["F8", "Ajouter le mot inconnu au dictionnaire personnel"],
  ["Retour arrière", "Annuler immédiatement la dernière correction automatique"],
  ["Ctrl + Alt + R", "Ouvrir la fenêtre Lecture sur le texte sélectionné"],
  ["Ctrl + Alt + C", "Ouvrir la Conjugaison sur le dernier verbe tapé"],
  ["Ctrl + Alt + K", "Ouvrir la Calculatrice parlante"],
];

const AUTO_MODES: [number, string][] = [
  [0, "Désactivée"],
  [1, "Orthographe seule"],
  [2, "Orthographe + grammaire"],
];

const PICTO_MODES: [number, string][] = [
  [0, "Désactivés"],
  [1, "Hors-ligne uniquement"],
  [2, "Hors-ligne + mots rares (Internet)"],
];

export default function Settings({ welcome }: { welcome: boolean }) {
  const [tab, setTab] = useState<Tab>(welcome ? "guide" : "reglages");
  const [cfg, setCfg] = useState<FullSettings | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [words, setWords] = useState<string[]>([]);
  const [newWord, setNewWord] = useState("");
  const [filter, setFilter] = useState("");
  const [update, setUpdate] = useState<UpdateInfo | null>(null);
  const [checking, setChecking] = useState(false);
  const win = useMemo(() => getCurrentWindow(), []);

  useEffect(() => {
    invoke<FullSettings>("get_full_settings")
      .then((s) => {
        setCfg(s);
        setLoadError(null);
      })
      .catch((err) => setLoadError(String(err)));
    invoke<string[]>("list_custom_words").then(setWords).catch(() => {});
    const offFull = listen<FullSettings>("full-settings", (e) => {
      setCfg(e.payload);
      setLoadError(null);
    });
    const offUpd = listen<UpdateInfo>("update", (e) => {
      setUpdate(e.payload);
      setChecking(false);
    });
    const esc = (e: KeyboardEvent) => {
      if (e.key === "Escape") win.close().catch(() => {});
    };
    window.addEventListener("keydown", esc);
    return () => {
      offFull.then((f) => f()).catch(() => {});
      offUpd.then((f) => f()).catch(() => {});
      window.removeEventListener("keydown", esc);
    };
  }, [win]);

  const addWord = async (e: React.FormEvent) => {
    e.preventDefault();
    const w = newWord.trim();
    if (!w) return;
    try {
      setWords(await invoke<string[]>("add_custom_word", { word: w }));
      setNewWord("");
    } catch {
      /* erreur ignorée */
    }
  };

  const removeWord = async (word: string) => {
    try {
      setWords(await invoke<string[]>("remove_custom_word", { word }));
    } catch {
      /* erreur ignorée */
    }
  };

  const filteredWords = useMemo(() => {
    const q = filter.trim().toLowerCase();
    return q ? words.filter((w) => w.includes(q)) : words;
  }, [words, filter]);

  const grammarOk = cfg?.grammar_status.includes("active") ?? false;

  return (
    <div className="settings">
      <header className="titlebar" data-tauri-drag-region>
        <span className="title" data-tauri-drag-region>
          KaneDys {cfg ? `v${cfg.version}` : ""}
        </span>
        <nav className="tabs" role="tablist" aria-label="Sections">
          <button
            role="tab"
            aria-selected={tab === "reglages"}
            className={tab === "reglages" ? "on" : ""}
            onClick={() => setTab("reglages")}
          >
            Réglages
          </button>
          <button
            role="tab"
            aria-selected={tab === "dictionnaire"}
            className={tab === "dictionnaire" ? "on" : ""}
            onClick={() => setTab("dictionnaire")}
          >
            Dictionnaire {words.length > 0 ? `(${words.length})` : ""}
          </button>
          <button
            role="tab"
            aria-selected={tab === "guide"}
            className={tab === "guide" ? "on" : ""}
            onClick={() => setTab("guide")}
          >
            Guide &amp; Raccourcis
          </button>
        </nav>
        <div className="win-buttons">
          <button onClick={() => win.minimize().catch(() => {})} aria-label="Réduire" title="Réduire">
            <svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
              <path d="M5 12h14" />
            </svg>
          </button>
          <button className="close" onClick={() => win.close().catch(() => {})} aria-label="Fermer" title="Fermer (Échap)">
            <svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
              <path d="M6 6l12 12M18 6 6 18" />
            </svg>
          </button>
        </div>
      </header>

      <main className="body">
        {welcome && tab === "guide" && (
          <section className="hero">
            <h1>Bienvenue dans KaneDys</h1>
            <p>
              La barre d&apos;aide flotte en haut de ton écran et t&apos;accompagne dans <b>toutes tes applications</b> (Word,
              LibreOffice, navigateur, Pronote, bloc-notes…). Tout fonctionne localement sur ton PC : tes textes ne quittent
              jamais l&apos;ordinateur.
            </p>
            <div className="hero-actions">
              <button className="primary" onClick={() => setTab("reglages")}>
                Personnaliser les réglages
              </button>
              <button onClick={() => invoke("open_reader").catch(() => {})}>Essayer la Lecture</button>
              <button onClick={() => invoke("open_conj").catch(() => {})}>Conjugaison</button>
              <button onClick={() => invoke("open_calc").catch(() => {})}>Calculatrice</button>
            </div>
          </section>
        )}

        {tab === "reglages" && !cfg && (
          <div className="stack">
            <section className="card">
              <p className="empty-list">
                {loadError ? `Impossible de charger les réglages : ${loadError}` : "Chargement des réglages…"}
              </p>
            </section>
          </div>
        )}

        {tab === "reglages" && cfg && (
          <div className="stack">
            <section className="card">
              <h2>Correction automatique au fil de la frappe</h2>
              <p className="desc">Choisis ce que KaneDys corrige automatiquement dès que tu termines un mot.</p>
              <div className="seg" role="radiogroup" aria-label="Mode de correction automatique">
                {AUTO_MODES.map(([val, label]) => (
                  <button
                    key={val}
                    role="radio"
                    aria-checked={cfg.auto === val}
                    className={cfg.auto === val ? "on" : ""}
                    onClick={() => invoke<FullSettings>("set_auto_mode", { mode: val }).then(setCfg).catch(() => {})}
                  >
                    {label}
                  </button>
                ))}
              </div>
              <div className={"status-pill" + (grammarOk ? " ok" : "")}>
                <span className="dot" aria-hidden="true" />
                {cfg.grammar_status}
              </div>
            </section>

            <section className="card">
              <h2>Pictogrammes ARASAAC</h2>
              <p className="desc">Affiche une petite image à côté des mots proposés pour aider à les reconnaître vite.</p>
              <div className="seg" role="radiogroup" aria-label="Mode de pictogrammes">
                {PICTO_MODES.map(([val, label]) => (
                  <button
                    key={val}
                    role="radio"
                    aria-checked={cfg.pictos === val}
                    className={cfg.pictos === val ? "on" : ""}
                    onClick={() => invoke<FullSettings>("set_pictos_mode", { mode: val }).then(setCfg).catch(() => {})}
                  >
                    {label}
                  </button>
                ))}
              </div>
            </section>

            <section className="card">
              <h2>Confort et démarrage</h2>
              <label className="toggle-row">
                <span>
                  <b>Lecture audio au survol</b>
                  <small>Lit à voix haute les mots proposés quand tu passes la souris dessus</small>
                </span>
                <input
                  type="checkbox"
                  checked={cfg.audio}
                  onChange={(e) => invoke<FullSettings>("set_audio", { on: e.target.checked }).then(setCfg).catch(() => {})}
                />
              </label>
              <label className="toggle-row">
                <span>
                  <b>Deux espaces = un point</b>
                  <small>Comme sur un téléphone : deux espaces rapides après un mot ajoutent un point</small>
                </span>
                <input
                  type="checkbox"
                  checked={cfg.double_space}
                  onChange={(e) => invoke<FullSettings>("set_double_space_opt", { on: e.target.checked }).then(setCfg).catch(() => {})}
                />
              </label>
              <label className="toggle-row">
                <span>
                  <b>Démarrer avec Windows</b>
                  <small>Lance KaneDys automatiquement à l&apos;ouverture de ta session</small>
                </span>
                <input
                  type="checkbox"
                  checked={cfg.autostart}
                  onChange={(e) => invoke<FullSettings>("set_autostart_opt", { on: e.target.checked }).then(setCfg).catch(() => {})}
                />
              </label>
              <label className="toggle-row">
                <span>
                  <b>Démarrer barre masquée</b>
                  <small>Reste discret dans la zone de notification jusqu&apos;à Ctrl+Alt+L</small>
                </span>
                <input
                  type="checkbox"
                  checked={cfg.start_hidden}
                  onChange={(e) => invoke<FullSettings>("set_start_hidden_opt", { on: e.target.checked }).then(setCfg).catch(() => {})}
                />
              </label>
            </section>

            <section className="card update-row">
              <div>
                <h2>Mises à jour</h2>
                <p className="desc">
                  Version installée : <b>KaneDys {cfg.version}</b>
                  {update ? ` · ${update.message}` : ""}
                </p>
              </div>
              <div className="update-actions">
                {update?.state === "available" ? (
                  <button className="primary" onClick={() => invoke("install_update").catch(() => {})}>
                    Installer v{update.version}
                  </button>
                ) : (
                  <button
                    disabled={checking || !cfg.updater_available}
                    onClick={() => {
                      setChecking(true);
                      invoke("check_update").catch(() => setChecking(false));
                    }}
                  >
                    {checking ? "Vérification…" : "Rechercher une mise à jour"}
                  </button>
                )}
              </div>
            </section>
          </div>
        )}

        {tab === "dictionnaire" && (
          <div className="stack">
            <section className="card">
              <h2>Dictionnaire personnel</h2>
              <p className="desc">
                Ajoute des prénoms, noms de famille ou mots de cours. Les mots présents ici (ou validés avec <b>F8</b>) ne
                seront plus jamais corrigés.
              </p>
              <form className="add-form" onSubmit={addWord}>
                <input
                  value={newWord}
                  onChange={(e) => setNewWord(e.target.value)}
                  placeholder="Ajouter un mot (ex. prénom, ville, terme de cours)…"
                  spellCheck={false}
                />
                <button type="submit" className="primary" disabled={!newWord.trim()}>
                  Ajouter
                </button>
              </form>
              {words.length > 8 && (
                <input
                  className="filter-input"
                  value={filter}
                  onChange={(e) => setFilter(e.target.value)}
                  placeholder="Filtrer mes mots…"
                  spellCheck={false}
                />
              )}
              {filteredWords.length === 0 ? (
                <p className="empty-list">
                  {words.length === 0
                    ? "Aucun mot personnel enregistré pour l'instant."
                    : "Aucun mot ne correspond à ce filtre."}
                </p>
              ) : (
                <ul className="word-chips">
                  {filteredWords.map((w) => (
                    <li key={w}>
                      <span>{w}</span>
                      <button
                        type="button"
                        onClick={() => removeWord(w)}
                        aria-label={`Retirer ${w}`}
                        title={`Retirer « ${w} » du dictionnaire`}
                      >
                        ×
                      </button>
                    </li>
                  ))}
                </ul>
              )}
            </section>
          </div>
        )}

        {tab === "guide" && (
          <div className="stack">
            <section className="card">
              <h2>Raccourcis clavier</h2>
              <div className="shortcuts">
                {SHORTCUTS.map(([keys, desc]) => (
                  <div className="shortcut-row" key={keys}>
                    <kbd>{keys}</kbd>
                    <span>{desc}</span>
                  </div>
                ))}
              </div>
            </section>

            <section className="card">
              <h2>Confidentialité &amp; Licences</h2>
              <p className="desc">
                KaneDys fonctionne <b>100 % localement</b> : aucun texte tapé n&apos;est envoyé sur Internet (les
                pictogrammes en ligne, optionnels, ne transmettent qu&apos;un numéro d&apos;image ARASAAC).
              </p>
              <p className="credits">
                Licence GPL-3.0 · Ressources : Lexique 3.83 (CC BY-SA 4.0), Verbiste (GPL), Grammalecte 2.3.0 (GPL 3),
                Tatoeba (CC BY 2.0 FR), Pictogrammes ARASAAC — Sergio Palao / Gouvernement d&apos;Aragon (CC BY-NC-SA, usage
                non commercial), OpenDyslexic (SIL OFL 1.1).
              </p>
            </section>
          </div>
        )}
      </main>
    </div>
  );
}
