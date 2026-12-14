import { createRoot } from "react-dom/client";
import App from "./App";
import Calculator from "./Calculator";
import Conjugation from "./Conjugation";
import Reader from "./Reader";
import Settings from "./Settings";
import "./styles.css";

// Même bundle pour les cinq fenêtres : barre, conjugaison (#conj=verbe), lecture (#lire), calculatrice (#calc), réglages (#settings)
let hash = "";
try {
  hash = decodeURIComponent(window.location.hash.slice(1));
} catch {
  hash = window.location.hash.slice(1);
}
const root = createRoot(document.getElementById("root")!);

if (hash.startsWith("calc")) {
  document.title = "KaneDys — Calculatrice";
  document.documentElement.classList.add("calc-page");
  root.render(<Calculator />);
} else if (hash.startsWith("lire")) {
  document.title = "KaneDys — Lecture";
  document.documentElement.classList.add("reader-page");
  root.render(<Reader />);
} else if (hash.startsWith("conj")) {
  document.title = "KaneDys — Conjugaison";
  document.documentElement.classList.add("conj-page");
  root.render(<Conjugation initial={hash.split("=")[1] ?? ""} />);
} else if (hash.startsWith("settings")) {
  document.title = "KaneDys — Réglages & Guide";
  document.documentElement.classList.add("settings-page");
  root.render(<Settings welcome={hash.includes("welcome")} />);
} else {
  document.title = "KaneDys";
  root.render(<App />);
}
