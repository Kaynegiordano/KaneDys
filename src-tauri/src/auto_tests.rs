//! Tests de la correction automatique et des règles ajoutées avec elle.

use crate::custom;
use crate::grammar::{auto_fix, auto_fixes, check};
use crate::lexicon::tests::lex;

/// La correction du dernier mot. Un mot inconnu attend son voisin de droite avant d'être remplacé tout seul :
/// à l'espace il reste en l'état, à la ponctuation ou à Entrée (la phrase est finie) il est corrigé.
fn auto(s: &str, term: char, mode: u8) -> Option<(String, String)> {
    let chars: Vec<char> = s.chars().collect();
    auto_fix(lex(), &chars, term, mode)
        .or_else(|| if term == ' ' { auto_fix(lex(), &chars, '\n', mode) } else { None })
        .map(|c| (c.original, c.replacement))
}

fn fixes(s: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = s.chars().collect();
    check(lex(), &chars).into_iter().map(|c| (c.original, c.replacement)).collect()
}

#[test]
fn applique_seul() {
    let yes = [
        ("la mezon", ' ', "mezon", "maison"),
        ("une ecole", ' ', "ecole", "école"),
        ("j'ai fait bocou", ' ', "bocou", "beaucoup"),
        ("c'est dificil", '.', "dificil", "difficile"),
        ("Bonojur", ' ', "Bonojur", "Bonjour"),
        ("elle a emfant", ' ', "emfant", "enfant"),
        ("ils mange", ' ', "mange", "mangent"),
        ("il a manger", ' ', "manger", "mangé"),
        ("elle est parti", ' ', "parti", "partie"),
        ("tu peu", ' ', "peu", "peux"),
        ("ils son", ' ', "son", "sont"),
        ("les chat", ',', "chat", "chats"),
        ("les chats dorme", ' ', "dorme", "dorment"),
    ];
    let mut failed = Vec::new();
    for (s, term, from, to) in yes {
        let got = auto(s, term, custom::FULL);
        println!("{s:<22} + {term:?} -> {got:?}");
        if got != Some((from.to_string(), to.to_string())) {
            failed.push(s);
        }
    }
    assert!(failed.is_empty(), "non appliquées : {failed:?}");
}

#[test]
fn ne_touche_pas() {
    let no = [
        ("il nous parle", ' '),
        ("je parle avec Paul", ' '),
        ("sur youtube", ' '),
        ("envoie un SMS", ' '),
        ("mon pseudo", ' '),
        ("ke", ' '),
        ("il commence a", ' '), // a / à dépend du mot suivant : rien tant qu'il n'est pas tapé
        ("jean@gmail", '.'),
        ("www.mezon", '.'),
        ("mon_fichier", '.'),
        ("le 3eme", ' '),
        ("il et", ' '),
        ("c'est super", ' '),
    ];
    let hit: Vec<_> = no.iter().filter_map(|(s, t)| auto(s, *t, custom::FULL).map(|r| format!("{s} -> {r:?}"))).collect();
    assert!(hit.is_empty(), "corrigé à tort : {hit:#?}");
}

#[test]
fn modes() {
    assert!(auto("la mezon", ' ', custom::SPELLING).is_some());
    assert!(auto("ils mange", ' ', custom::SPELLING).is_none());
    assert!(auto("la mezon", ' ', custom::OFF).is_none());
    assert!(auto("ils mange", ' ', custom::FULL).is_some());
}

#[test]
fn nouvelles_regles() {
    let cases = [
        ("il ma dit ", "ma", "m'a"),
        ("elle ta donné ", "ta", "t'a"),
        ("il la mangé ", "la", "l'a"),
        ("se chat est gros ", "se", "ce"),
        ("il peu venir ", "peu", "peut"),
        ("elle est parti ", "parti", "partie"),
        ("elles sont content ", "content", "contentes"),
        ("ils sont content ", "content", "contents"),
        ("elle est très grand ", "grand", "grande"),
        ("elle est tombé ", "tombé", "tombée"),
    ];
    let mut failed = Vec::new();
    for (s, from, to) in cases {
        let f = fixes(s);
        println!("{s:<26} -> {f:?}");
        if !f.iter().any(|(a, b)| a == from && b == to) {
            failed.push(s);
        }
    }
    let clean = [
        "elle est partie ",
        "il est parti ",
        "ils sont partis ",
        "elle est grande ",
        "je suis content ",
        "nous sommes contents ",
        "il la mange ",
        "il se lave ",
        "ma mère est là ",
        "la vue est belle ",
        "il mange peu ",
        "elle est ici ",
        "ils sont gentils ",
        "elles sont parties ",
    ];
    let noisy: Vec<String> = clean
        .iter()
        .filter_map(|s| {
            let f = fixes(s);
            (!f.is_empty()).then(|| format!("{s} -> {f:?}"))
        })
        .collect();
    assert!(failed.is_empty() && noisy.is_empty(), "manqués : {failed:?}\nfausses alertes : {noisy:#?}");
}

/// Toutes les corrections faites quand le dernier mot se termine (y compris sur les mots d'avant).
/// Les corrections à la frappe de `term`, puis à Entrée (un mot inconnu attend son voisin ou la fin de la phrase).
fn all(s: &str, term: char) -> Vec<(String, String)> {
    let chars: Vec<char> = s.chars().collect();
    let mut v: Vec<(String, String)> =
        auto_fixes(lex(), &chars, term, custom::FULL).into_iter().map(|c| (c.original, c.replacement)).collect();
    if term == ' ' {
        for c in auto_fixes(lex(), &chars, '\n', custom::FULL) {
            if !v.iter().any(|(a, _)| *a == c.original) {
                v.push((c.original, c.replacement));
            }
        }
    }
    v
}

#[test]
fn selon_la_phrase() {
    let yes = [
        // le mot d'avant, corrigé quand la suite le confirme
        ("il commence a manger", "a", "à"),
        ("il et grand", "et", "est"),
        ("il et très grand", "et", "est"),
        ("sa va", "sa", "ça"),
        ("il ma dit", "ma", "m'a"),
        ("elle la mangé", "la", "l'a"),
        ("se matin", "se", "ce"),
        ("leur parents", "leur", "leurs"),
        // le mot lui-même, choisi selon ce qui précède
        ("il ces", "ces", "sait"),
        ("je ces", "ces", "sais"),
        ("on cent", "cent", "sent"),
        ("les mezon", "mezon", "maisons"),
        ("il a manjé", "manjé", "mangé"),
        ("il va manjé", "manjé", "manger"),
        ("ils manjai", "manjai", "mangeaient"),
        ("les zami", "zami", "amis"),
        ("des zenfan", "zenfan", "enfants"),
        ("un nami", "nami", "ami"),
    ];
    let mut failed = Vec::new();
    for (s, from, to) in yes {
        let got = all(s, ' ');
        println!("{s:<24} -> {got:?}");
        if !got.iter().any(|(a, b)| a == from && b == to) {
            failed.push(s);
        }
    }
    let clean = [
        "il commence à manger",
        "elle et moi",
        "sa porte",
        "il sait",
        "les maisons",
        "il la mange",
        "ma mère",
        "il se lave",
        "leur dit",
        "elle aussi",
        "il est grand",
        "je sais",
        "nous deux",
        "on sent",
    ];
    let noisy: Vec<String> = clean
        .iter()
        .filter_map(|s| {
            let f = all(s, ' ');
            (!f.is_empty()).then(|| format!("{s} -> {f:?}"))
        })
        .collect();
    assert!(failed.is_empty() && noisy.is_empty(), "manqués : {failed:?}\nfausses alertes : {noisy:#?}");
}

#[test]
fn syllabes() {
    let l = lex();
    assert_eq!(l.syllables("maison"), vec!["mai", "son"]);
    assert_eq!(l.syllables("Chocolat"), vec!["Cho", "co", "lat"]);
    assert_eq!(l.syllables("youtube"), vec!["youtube"]);
}

#[test]
fn phrase_longue() {
    for s in ["ça va et il commence a manger", "il commence a manger", "et il commence a manger"] {
        let got = all(s, ',');
        println!("{s:<34} + ',' -> {got:?}");
        assert!(got.iter().any(|(a, b)| a == "a" && b == "à"), "{s}");
    }
}

#[test]
fn mots_rates_corriges_seuls() {
    // mal écrits : la meilleure proposition est appliquée sans F7
    let yes = [
        ("on va a l'ospital", ' ', "ospital", "hôpital"),
        ("il fait un exersice", ' ', "exersice", "exercice"),
        ("mon professur", ' ', "professur", "professeur"),
        ("un livre intéressan", ' ', "intéressan", "intéressant"),
        ("c'est un probleme", ' ', "probleme", "problème"),
        ("nous avons un devoire", ' ', "devoire", "devoir"),
        ("la matematique", ' ', "matematique", "mathématique"),
    ];
    for (s, term, from, to) in yes {
        let got = auto(s, term, custom::FULL);
        println!("{s:<26} + {term:?} -> {got:?}");
        assert_eq!(got, Some((from.to_string(), to.to_string())), "{s}");
    }
    // corrects ou ambigus : on ne touche à rien
    for s in ["Paul mange", "il y a Amélie", "on a rendez-vous", "la maison est grande", "mon prénom est Kylian"] {
        for term in [' ', '.'] {
            let got = fixes(&format!("{s}{term}")).into_iter().find(|_| false);
            println!("{s:<26} -> {got:?}");
            let auto = auto(s, term, custom::FULL);
            assert_eq!(auto, None, "{s}");
        }
    }
}

#[test]
fn etonnants() {
    for (s, term) in [
        ("j'ai un iphone", ' '), ("mon iphone", ' '), ("l'iphone", ' '), ("je ne", ' '), ("je ne sais", ' '),
        ("je n'ai", ' '), ("je ne veux", ' '), ("je ne suis", ' '), ("je ne", '.'), ("ne", ' '), ("je nes", ' '),
        ("youtube", ' '), ("sur whatsapp", ' '), ("sur tiktok", ' '), ("il joue a fortnite", ' '), ("mon pc", ' '),
    ] {
        println!("{s:<24} + {term:?} -> {:?}", auto(s, term, custom::FULL));
    }
}

#[test]
fn mots_a_laisser() {
    let mut changed = Vec::new();
    for w in [
        "mdr", "ptdr", "wesh", "genre", "ouf", "meuf", "kiffer", "chelou", "tkt", "frero", "gamer", "gaming", "skin", "skins",
        "lol", "stream", "like", "liker", "follow", "story", "reels", "tiktok", "snap", "insta", "gta", "fifa", "mbappe",
        "messi", "ronaldo", "zelda", "mario", "sonic", "pixel", "pc", "usb", "hdmi", "ram", "ssd", "gpu", "wifi", "ps5",
        "chatgpt", "gpt", "claude", "ia", "emoji", "twitch", "paypal", "amazon", "uber", "tesla", "lego", "naruto", "goku",
        "okay", "bref", "daron", "reuf", "relou", "zinzin", "wallah", "bg", "oklm", "jpp", "svp", "stp", "bcp", "pk", "pcq",
    ] {
        for sentence in [format!("c'est {w}"), format!("j'ai {w}"), format!("mon {w}")] {
            if let Some((a, b)) = auto(&sentence, ' ', custom::FULL) {
                if !changed.contains(&format!("{a}>{b}")) {
                    changed.push(format!("{a}>{b}"));
                }
            }
        }
    }
    println!("CHANGES: {changed:?}");
}

#[test]
fn sans_accents() {
    // frappe réelle : chaque mot est corrigé (ou non) avant de taper le suivant
    let run = |phrase: &str| -> String {
        let mut typed: Vec<char> = Vec::new();
        for w in phrase.split(' ') {
            typed.extend(w.chars());
            for c in crate::grammar::auto_fixes(lex(), &typed, ' ', custom::FULL).into_iter().rev() {
                typed.splice(c.start..c.end, c.replacement.chars());
            }
            typed.push(' ');
        }
        typed.into_iter().collect::<String>().trim_end().to_string()
    };
    let cases = [
        ("Ok, ok je vois ou ca peche un peu. Je vais ecrire sans accent pour voir ce que ca donne .", ""),
        ("ou est mon sac", "où est mon sac"),
        ("je ne sais pas ou il habite", "je ne sais pas où il habite"),
        ("c'est l'endroit ou il dort", "c'est l'endroit où il dort"),
        ("toi ou moi", "toi ou moi"),
        ("il ou elle", "il ou elle"),
        ("tu veux du the ou du cafe", "tu veux du thé ou du café"),
        ("il mange ou il dort", "il mange ou il dort"),
        ("elle a mange une pomme", "elle a mangé une pomme"),
        ("je suis alle a l'ecole hier", "je suis allé à l'école hier"),
        ("ca va tres bien", "ça va très bien"),
        ("la peche est ouverte", "la pêche est ouverte"),
        ("il a peche un poisson", "il a pêché un poisson"),
        ("le pere et la mere", "le père et la mère"),
        ("ca peche", "ça pèche"),
        ("je vois ou ca peche", "je vois où ça pèche"),
        ("il va a la peche au poisson", "il va à la pêche au poisson"),
        ("la peche est un fruit", "la pêche est un fruit"),
        ("c'est un peche selon l'eglise", "c'est un péché selon l'église"),
        ("il y a une tache sur la chemise", "il y a une tache sur la chemise"),
        ("j'ai une tache sur ma chemise", "j'ai une tache sur ma chemise"),
        ("c'est ma tache de devoirs", "c'est ma tâche de devoirs"),
        // l'accent, puis l'accord avec « les fruits »
        ("les fruits sont mur", "les fruits sont mûrs"),
        ("le mur de la maison", "le mur de la maison"),
        ("bien sur", "bien sûr"),
        ("bien sur que oui", "bien sûr que oui"),
        ("je suis sur de moi", "je suis sûr de moi"),
        ("le chat est sur la table", "le chat est sur la table"),
        ("il habite a cote de chez moi", "il habite à côté de chez moi"),
        // la phrase a déjà son verbe : « a » est la préposition « à »
        ("on mange des pates a la sauce", "on mange des pâtes à la sauce"),
    ];
    for (input, want) in cases {
        let got = run(input);
        println!("{input}
   -> {got}");
        if !want.is_empty() {
            assert_eq!(got, want);
        }
    }
}


/// Frappe réelle d'une phrase : chaque mot est corrigé (ou non) avant de taper le suivant.
fn frappe(phrase: &str) -> String {
    let mut typed: Vec<char> = Vec::new();
    for w in phrase.split(' ') {
        typed.extend(w.chars());
        for c in crate::grammar::auto_fixes(lex(), &typed, ' ', custom::FULL).into_iter().rev() {
            typed.splice(c.start..c.end, c.replacement.chars());
        }
        typed.push(' ');
    }
    typed.into_iter().collect::<String>().trim_end().to_string()
}

#[test]
fn comme_ca_se_prononce() {
    let cas = [
        ("voila voila ça ne corrige rien encore c'est chiant", "voilà voilà ça ne corrige rien encore c'est chiant"),
        ("je fé plein de faute dorthograph", "je fais plein de faute d'orthographe"),
        ("jai fini", "j'ai fini"),
        ("je vé a la mezon", "je vais à la maison"),
        ("tu fé quoi", "tu fais quoi"),
        ("il fé beau", "il fait beau"),
        ("je pe pas venir", "je peux pas venir"),
        ("je sui fatigué", "je suis fatigué"),
        ("lecole est fermé", "l'école est fermé"),
    ];
    let mut ko = Vec::new();
    for (entree, voulu) in cas {
        let got = frappe(entree);
        println!("FRAPPE {entree}
    -> {got}");
        if got != voulu {
            ko.push((entree, got));
        }
    }
    println!("ECARTS {ko:?}");
}

#[test]
fn fautes_courantes_quotidien() {
    let cas = [
        ("Salut comment ca va ? j'aime pattrop la sauce", "Salut comment ça va ? j'aime pas trop la sauce"),
        (
            "Je regarde youtube, c'est cool ca marche plutot bien, a voir dans le tem si c'est efficace",
            "Je regarde youtube, c'est cool ça marche plutôt bien, à voir dans le temps si c'est efficace",
        ),
        ("j'aime patrop la sauce", "j'aime pas trop la sauce"),
        ("j'aime pabbien ca", "j'aime pas bien ça"),
        ("rien a voir", "rien à voir"),
        ("c'est facile a faire", "c'est facile à faire"),
        ("c'est tre bien", "c'est très bien"),
        ("dan le jardin", "dans le jardin"),
        ("au fon du sac", "au fond du sac"),
        ("commeca c'est mieux", "comme ça c'est mieux"),
        ("en faite j'aime bien", "en fait j'aime bien"),
        ("jpense que oui", "je pense que oui"),
        ("jsais pas", "je sais pas"),
    ];
    for (entree, voulu) in cas {
        let got = frappe(entree);
        assert_eq!(got, voulu, "entrée : {entree}");
    }
}

#[test]
fn fautes_dys_cahiers() {
    use crate::eval_tests::tape;
    let cas = [
        // confusions d'accents (é / è / ê) et mots scolaires longs
        ("la méme mesure", "la même mesure"),
        ("on gagne 5 piéces", "on gagne 5 pièces"),
        ("une piéce", "une pièce"),
        ("sur le repére", "sur le repère"),
        ("au centiéme prés", "au centième près"),
        ("le triangle est isocéle", "le triangle est isocèle"),
        ("deux droites paralléles", "deux droites parallèles"),
        ("les régles d'addition", "les règles d'addition"),
        ("le perimétre du rectangle", "le périmètre du rectangle"),
        ("nom d'un quadrilatére", "nom d'un quadrilatère"),
        ("l'hectométre", "l'hectomètre"),
        ("Deux angles sont complementaires", "Deux angles sont complémentaires"),
        ("la symetrie centralle", "la symétrie centrale"),
        // phonétique DYS (e muet + s/c/g, tion non nasal, bs->ps, n devant b/p)
        ("avec paranthéses", "avec parenthèses"),
        ("dans les parantéses", "dans les parenthèses"),
        ("pour additioner deux nombres", "pour additionner deux nombres"),
        ("on additione les distances", "on additionne les distances"),
        ("l'absisse du point est 2", "l'abscisse du point est 2"),
        ("l'axe des absisse", "l'axe des abscisses"),
        ("une soustration de nombres", "une soustraction de nombres"),
        ("Trois graduatiom valent 3", "Trois graduations valent 3"),
        ("une graduationt vaut 7", "une graduation vaut 7"),
        ("un nombe positif", "un nombre positif"),
        ("de nonbre relatif", "de nombre relatif"),
        ("les deux nombres nont pas le méne signe", "les deux nombres n'ont pas le même signe"),
        ("construire le parolélogramme", "construire le parallélogramme"),
        ("donque les deux sont opposés", "donc les deux sont opposés"),
        // apostrophes (manquante, parasite) et élisions
        ("c'est lopposé de 5", "c'est l'opposé de 5"),
        ("pour l'ocaliser le point", "pour localiser le point"),
        ("l'orqu'on divise", "lorsqu'on divise"),
        ("lorsque on multiplie", "lorsqu'on multiplie"),
        ("lorque ils ont la méme distance", "lorsqu'ils ont la même distance"),
        ("lorsqon fait fair un demi-tour on obtien G", "lorsqu'on fait faire un demi-tour on obtient G"),
        // homophones, préposition à et accords bidirectionnels
        ("un article coute 60 euros et il est soldé a 20", "un article coûte 60 euros et il est soldé à 20"),
        ("la distances a zéro de 5", "la distance à zéro de 5"),
        ("égale a la moitié", "égale à la moitié"),
        ("les deux a deux", "les deux à deux"),
        ("1 grand careaux a pour coté 2", "1 grand carreaux a pour côté 2"),
        ("dans lordre croisant", "dans l'ordre croissant"),
        ("dans l'ordre décroisant", "dans l'ordre décroissant"),
        ("le plus grant est le plus éloigner de zéro", "le plus grand est le plus éloigné de zéro"),
        ("ont ogmente son salaire", "on augmente son salaire"),
        ("quel sera sa nouvelle paye", "quelle sera sa nouvelle paye"),
        ("les point suivant", "les points suivants"),
        ("l'axe horizontale", "l'axe horizontal"),
        ("les diagonal du losange", "les diagonales du losange"),
        ("les resultats obtenus sons des nombres entier", "les résultats obtenus sont des nombres entiers"),
        ("la mêmes façons", "la même façon"),
        ("l'autres est positif", "l'autre est positif"),
        ("au côté oppose", "au côté opposé"),
        ("un demie tour", "un demi tour"),
        // exemples supplémentaires de dictées DYS et CultureDys
        ("L'enfant ce mais à tramber.", "L'enfant se met à trembler."),
        ("Le monstre à quomensé à travailler et javait du mal.", "Le monstre a commencé à travailler et j'avais du mal."),
        ("tu ira au lit san manger.", "tu iras au lit sans manger."),
        ("Ma soeur a oublié son parapli mais la plui", "Ma sœur a oublié son parapluie mais la pluie"),
        ("cecer de trembler.", "cesser de trembler."),
        ("Eureussement les petits nains qui le servent", "Heureusement les petits nains qui le servent"),
        ("dans la canpagne, à ses socupation.", "dans la campagne, à ses occupations."),
        ("3 côté egaux", "3 côtés égaux"),
        ("3 engles", "3 angles"),
        ("Un trianges est une figure plane fermé.", "Un triangle est une figure plane fermée."),
        ("un saque", "un sac"),
        ("un styleau", "un stylo"),
        ("une phaute", "une faute"),
        ("un boukain", "un bouquin"),
        ("la farmacy", "la pharmacie"),
        ("un kalandrié", "un calendrier"),
        ("c'est tipic", "c'est typique"),
        ("Jetai chez moua quan je me sui souvenu qon éter mercrdi.", "J'étais chez moi quand je me suis souvenu qu'on était mercredi."),
        ("Cétai l'heure du gouter alor jai couru dan la cuisine pour me fair amanger.", "C'était l'heure du goûter alors j'ai couru dans la cuisine pour me faire à manger."),
        ("ils nous obligent a utilisé des stratégies contraignantes.", "ils nous obligent à utiliser des stratégies contraignantes."),
        ("dans certains exercice on s'est fixer un objectif.", "dans certains exercices on s'est fixé un objectif."),
        ("ses parents on fait la demande", "ses parents ont fait la demande"),
    ];
    for (entree, voulu) in cas {
        let got = tape(entree);
        assert_eq!(got, voulu, "entrée : {entree}");
    }
    // contrôles : aucune fausse alerte
    for juste in [
        "on donne deux nombres opposés",
        "le côté opposé au sommet",
        "les droites parallèles et sécantes",
        "l'axe horizontal et l'axe vertical",
        "les abscisses et les ordonnées",
        "il a obtenu deux nombres décimaux",
        "elle a fait un demi-tour",
    ] {
        assert_eq!(tape(juste), juste, "contrôle abîmé : {juste}");
    }
}

#[test]
fn conjugaison_et_dys_narratif() {
    let tape = |phrase: &str| -> String {
        let mut buf: Vec<char> = Vec::new();
        for ch in phrase.chars() {
            if matches!(ch, ' ' | '.' | ',' | '?' | '!' | ';' | ':') {
                for c in auto_fixes(lex(), &buf, ch, custom::FULL).into_iter().rev() {
                    buf.splice(c.start..c.end, c.replacement.chars());
                }
            }
            buf.push(ch);
        }
        for c in auto_fixes(lex(), &buf, '\n', custom::FULL).into_iter().rev() {
            buf.splice(c.start..c.end, c.replacement.chars());
        }
        buf.into_iter().collect()
    };

    let cas = [
        // conjugaison collège : irréguliers régularisés
        ("ils faisent leurs devoirs.", "ils font leurs devoirs."),
        ("vous faisez bien.", "vous faites bien."),
        ("vous disez la vérité.", "vous dites la vérité."),
        ("ils prenent le bus.", "ils prennent le bus."),
        ("je verai demain.", "je verrai demain."),
        ("je pourai venir.", "je pourrai venir."),
        ("j'ai ouvri la porte.", "j'ai ouvert la porte."),
        ("il a prennu le train.", "il a pris le train."),
        ("Yvain tira son épé et coura.", "Yvain tira son épée et courut."),
        ("Ensemble, ils vainquèrent de nombreu ennemis.", "Ensemble, ils vainquirent de nombreux ennemis."),
        // subjonctif après déclencheurs du collège
        ("il faut que tu fais tes devoirs.", "il faut que tu fasses tes devoirs."),
        ("il faut que je suis prêt.", "il faut que je sois prêt."),
        ("il faut qu'il va au collège.", "il faut qu'il aille au collège."),
        ("pour qu'il vient demain.", "pour qu'il vienne demain."),
        ("bien qu'il est fatigué.", "bien qu'il soit fatigué."),
        // auxiliaire être obligatoire
        ("il a tombé dans la cour.", "il est tombé dans la cour."),
        ("ils ont parti hier.", "ils sont partis hier."),
        // « les si n'aiment pas les -rait » & conditionnel après si + imparfait
        ("si j'aurais su je serais venu.", "si j'avais su je serais venu."),
        ("Si j'avé le choi, je choisiré l'opsion téatre parce que j'adoreré monté sur sène.",
         "Si j'avais le choix, je choisirais l'option théâtre parce que j'adorerais monter sur scène."),
        ("Ma mère m'a dit que si je travaillai bien, elle m'achèteré un nouvelle ordinateur.",
         "Ma mère m'a dit que si je travaillais bien, elle m'achèterait un nouvel ordinateur."),
        ("S'il pleuvé, nous irion visité le musé ou nous jouerion aux carte.",
         "S'il pleuvait, nous irions visiter le musée ou nous jouerions aux cartes."),
        // nous / vous en subordonnée, -ons / -ont croisés, sujets composés & coordonnés
        ("L'anné prochaine, quand nous seront au collège, tout changeras.",
         "L'année prochaine, quand nous serons au collège, tout changera."),
        ("Ensemble, nous marcheront et nous retrouveront nos ancien camarade.",
         "Ensemble, nous marcherons et nous retrouverons nos anciens camarades."),
        ("Les professeur nous donnerons surment bocou plus de travail.",
         "Les professeurs nous donneront sûrement beaucoup plus de travail."),
        ("Plus tar, nous raconteront ces histoir et ils rirons bocou.",
         "Plus tard, nous raconterons ces histoires et ils riront beaucoup."),
        ("Paul et moi mange une pomme.", "Paul et moi mangeons une pomme."),
        ("mon frère et toi part demain.", "mon frère et toi partez demain."),
        ("Je vous remercierez de bien vouloir validé ces documents dès que vous les aurait reçu.",
         "Je vous remercierai de bien vouloir valider ces documents dès que vous les aurez reçus."),
        // neutralisation [é]/[è] en -é, participes/infinitifs sans auxiliaire
        ("On avé pri dé sandwiche é dé boutèye d'eau.", "On avait pris des sandwiches et des bouteilles d'eau."),
        ("J'é éssayé de ratrapé le sac mé il floté tro vite.", "J'ai essayé de rattraper le sac mais il flottait trop vite."),
        ("Mé chaussur été trempé é j'avé perdu ma casquète préféré.",
         "Mes chaussures étaient trempées et j'avais perdu ma casquette préférée."),
        ("C'été une journé fatigante mé je m'en souviendré lontan.",
         "C'était une journée fatigante mais je m'en souviendrai longtemps."),
        ("Alor ils se son réuni é ils on juré de ne pas se séparé.",
         "Alors ils se sont réunis et ils ont juré de ne pas se séparer."),
        ("il aperçu un lion qui se baté contre un serpan.", "il aperçut un lion qui se battait contre un serpent."),
        ("Le canoé a comancé a penché é nou some tousse tombé dan l'eau glacé.",
         "Le canoé a commencé à pencher et nous sommes tous tombés dans l'eau glacée."),
        ("Toutacou le couran é devenu bocou plus fort.", "Tout à coup le courant est devenu beaucoup plus fort."),
        // dysorthographie : segmentation, surface, dyspraxie clavier
        ("au jour dui il pleut.", "aujourd'hui il pleut."),
        ("j'ai beau coup mangé.", "j'ai beaucoup mangé."),
        ("par ce que il pleut.", "parce qu'il pleut."),
        ("pasque c'est vrai.", "parce que c'est vrai."),
        ("lse enfants jouent.", "les enfants jouent."),
        ("Hier soir je sui passer voir l'aparteman don je t'avé parlé.",
         "Hier soir je suis passé voir l'appartement dont je t'avais parlé."),
        ("il est vrémen grand parapor à mon studio actuelle.",
         "il est vraiment grand par rapport à mon studio actuel."),
        ("du cou il fodra que j'achète un frigo si je le pren.",
         "du coup il faudra que j'achète un frigo si je le prends."),
        ("Dis moi à quel heure tu fini tes cour comme sa je part plus to.",
         "Dis moi à quelle heure tu finis tes cours comme ça je pars plus tôt."),
        ("C'est chien son à ses côtés.", "Ces chiens sont à ses côtés."),
        ("la montanie est grande.", "la montagne est grande."),
    ];
    for (entree, voulu) in cas {
        let got = tape(entree);
        assert_eq!(got, voulu, "entrée : {entree}");
    }

    // contrôles : aucune fausse correction sur des phrases justes
    for juste in [
        "je ne sais pas si j'aurais le temps.",
        "si j'avais le temps je mangerais plus.",
        "il a sorti le chien ce matin.",
        "il a fait un beau coup de maître.",
        "il lance un dé sur la table.",
        "Tout à coup il a crié.",
        "en été il fait très chaud.",
        "l'homme affamé a mangé toute la soupe.",
        "elle a mal autour du cou.",
    ] {
        assert_eq!(tape(juste), juste, "contrôle abîmé : {juste}");
    }
}

#[test]
fn barre_conjugaison_rapide() {
    let conj = crate::conj::Conjugator::load(include_str!("../data/conj.tsv"));
    let query = |s: &str| -> Vec<String> {
        let chars: Vec<char> = s.chars().collect();
        let word_len = chars.iter().rev().take_while(|c| c.is_alphabetic()).count();
        let typed: String = chars[chars.len() - word_len..].iter().collect();
        let toks = crate::grammar::tokenize(lex(), &chars);
        let idx = toks.len().saturating_sub(1);
        let h = crate::grammar::hint(lex(), &toks, idx);
        crate::bar_conjugations(lex(), &conj, &toks, idx, &typed, &h, 5)
            .into_iter()
            .map(|x| x.word)
            .collect()
    };

    assert_eq!(query("nous faire"), vec!["faisons", "faisions", "ferons", "avons fait", "fîmes"]);
    assert_eq!(query("ils prendre"), vec!["prennent", "prenaient", "prendront", "ont pris", "prirent"]);
    assert!(query("elle partir").contains(&"est partie".to_string()));
    assert_eq!(query("il faut que tu faire")[0], "fasses");
    assert_eq!(query("ils faisent")[0], "font");
    // après un modal ou un auxiliaire : pas de tableau de conjugaison (l'infinitif / participe reste attendu)
    assert!(query("je vais faire").is_empty());
    assert!(query("j'ai manger").is_empty());
}
