<script lang="ts">
  import PageHeader from '../components/PageHeader.svelte';
  import { onMount } from 'svelte';
  import OverlayView, { type View } from '../overlay/OverlayView.svelte';
  import { helpSections } from '../lib/help';
  import HelpAbout from '../components/HelpAbout.svelte';
  import HelpSearchBox from '../components/HelpSearchBox.svelte';
  import { helpSearch } from '../lib/helpSearch.svelte';
  import { nav } from '../lib/nav.svelte';
  import { settings } from '../lib/settings.svelte';
  import { status } from '../lib/status.svelte';
  import type { TabId } from '../lib/tabs';

  let s = $derived(status.value);
  let v = $derived(settings.value);
  let open = $derived(nav.helpSection);
  /** Un clic sur une section : on repart du haut (sinon une section courte s'ouvre avec son titre hors de vue). */
  function pick(id: typeof nav.helpSection) {
    nav.helpSection = id;
    // En cours de recherche, toutes les rubriques trouvées sont affichées : on va à celle choisie.
    if (helpSearch.active) document.querySelector(`[data-help="${id}"]`)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
    else window.scrollTo(0, 0);
  }
  /** Une rubrique est posée dans la page si elle est ouverte, ou pendant une recherche (qui lit le texte de toutes) ; elle est cachée si elle ne contient pas le mot. */
  const show = (id: string) => helpSearch.active || open === id;
  const hideSec = (id: string) => helpSearch.active && !helpSearch.matches.includes(id);
  /** Les touches en vigueur (réglables dans Dicter). */
  /** Le système sur lequel tourne Scriibe : l’Aide ne parle que de lui (touches, icône, autorisations, trousseau). */
  let os = $derived(status.os);
  let mac = $derived(os === 'macos');
  let linux = $derived(os === 'linux');
  let defaultDictate = $derived(mac ? 'Option droite' : 'Ctrl droit');
  let defaultTranslate = $derived(mac ? '⌘' : 'Maj');
  let defaultCommand = $derived(mac ? 'Maj gauche' : linux ? 'Ctrl gauche' : 'Alt gauche');
  let copyKey = $derived(mac ? '⌘C' : 'Ctrl+C');
  let pasteKey = $derived(mac ? '⌘V' : 'Ctrl+V');
  let trayNear = $derived(mac ? 'dans la barre des menus' : 'près de l’horloge');
  let trayIcon = $derived(mac ? 'L’icône de la barre des menus' : 'L’icône près de l’horloge');
  let editor = $derived(mac ? 'TextEdit' : linux ? 'un éditeur de texte' : 'le Bloc-notes');
  let pasteNote = $derived(
    mac
      ? 'Le plus souvent, c’est l’autorisation « Contrôle de l’appareil et accès aux données » (« Accessibilité » selon la version de macOS) qui manque, dans Réglages Système → Confidentialité et sécurité : active l’interrupteur de Scriibe, puis quitte Scriibe et relance-le.'
      : linux
        ? 'Dans un terminal, c’est Ctrl+Maj+V qui colle.'
        : 'Le collage est bloqué par Windows dans une fenêtre lancée en administrateur.',
  );
  let dictate = $derived(s?.dictation_label ?? defaultDictate);
  let translate = $derived(s?.translate_label ?? defaultTranslate);
  let command = $derived(s ? (s.command_label || 'une touche de commande (aucune n’est réglée : à choisir dans Dicter)') : defaultCommand);
  let language = $derived(
    ({ en: 'anglais', es: 'espagnol', de: 'allemand', it: 'italien', pt: 'portugais (Brésil)' } as Record<string, string>)[v?.translationLanguage ?? 'en'] ?? 'anglais',
  );

  onMount(() => void settings.load());

  /** Une phrase de la page sur ce qui part ou non sur Internet, d'après les moteurs choisis. */
  let privacySummary = $derived.by(() => {
    if (!v) return '';
    const voice = v.transcriptionEngine === 'whisper' ? 'ta voix reste sur cet ordinateur' : 'l’enregistrement de chaque dictée part chez Deepgram';
    const local = v.cleanupEngine === 'llamaCpp' || v.cleanupEngine === 'lmStudio' || v.cleanupEngine === 'ollama';
    const text =
      v.cleanupEngine === 'none'
        ? 'aucun modèle ne met le texte au propre (la traduction est alors indisponible)'
        : local
          ? 'le texte est mis au propre sur cet ordinateur'
          : 'le texte part chez OpenRouter pour être mis au propre';
    const everythingLocal = v.transcriptionEngine === 'whisper' && local;
    return `Avec tes réglages actuels, ${voice}, et ${text}.${everythingLocal ? ' Ta voix et ton texte restent sur cet ordinateur.' : ''}`;
  });

  /** L'indicateur dans ses trois états, avec le style, la couleur et la transparence réglés. */
  function sample(state: View['state']): View {
    return {
      visible: true,
      state,
      message: null,
      translation: null,
      mic: 'ok',
      level: 0.6,
      appearance: { enabled: true, style: v?.captureStyle ?? 'pill', position: 'center', color: v?.captureColor ?? 'scribe', opacity: v?.captureOpacity ?? 1 },
    };
  }
  const curve = Array.from({ length: 40 }, (_, i) => Math.max(0.1, 0.35 + 0.3 * Math.sin(i / 3) + 0.2 * Math.sin(i / 1.3)));
</script>

{#snippet go(label: string, tab: TabId, anchor?: string)}
  <button class="go" onclick={() => nav.go(tab, anchor)} title="Ouvrir : {label}">→ {label}</button>
{/snippet}

{#snippet example(said: string, pasted: string, note?: string)}
  <div class="example">
    <div class="line"><span class="who">Tu dis</span><i>« {said} »</i></div>
    <div class="line"><span class="who strong">Scriibe colle</span><b>{pasted}</b></div>
    {#if note}<div class="note">{note}</div>{/if}
  </div>
{/snippet}

{#snippet tip(text: string)}
  <div class="tip">💡 {text}</div>
{/snippet}

{#snippet question(q: string, answer: string)}
  <div class="q"><b>{q}</b><div>{answer}</div></div>
{/snippet}

<PageHeader title="Aide">Comment se servir de Scriibe, et à quoi sert chaque chose. Les boutons <b>→</b> ouvrent le bon réglage ; le <b>?</b> de chaque carte ouvre l’explication qui la concerne.</PageHeader>

<HelpSearchBox />

<div class="layout">
  <ul class="toc">
    {#each helpSections as sec (sec.id)}
      <li hidden={hideSec(sec.id)}><button class:active={open === sec.id} onclick={() => pick(sec.id)}>{sec.title}</button></li>
    {/each}
  </ul>

  <section class="card body" data-help-root>
    {#if show('start')}
    <div class="sec" data-help="start" hidden={hideSec('start')}>
      <h2>Premiers pas</h2>
      <p>Scriibe écrit à ta place dans n’importe quelle appli : tu maintiens une touche, tu parles, tu relâches, et le texte, propre et ponctué, se colle là où est ton curseur.</p>
      <ol class="steps">
        <li><b>Installe ce qu’il faut.</b> Pour tout faire sur cet ordinateur, il faut <b>whisper-server</b> et un modèle Whisper (la transcription), puis, si tu veux une mise au propre sans Internet, <b>llama-server</b> et un modèle. Les cartes d’installation (Moteurs et modèles) disent ce qui manque et, avant tout téléchargement, montre le nom, la taille réelle et la source : rien ne se télécharge sans ton accord.{#if mac} Sur Mac, la mise à jour de Scriibe installe les deux programmes ; pour les avoir sans attendre, installe-les avec Homebrew (« brew install whisper-cpp » puis « brew install llama.cpp », dans le Terminal) ; les cartes proposent ensuite les modèles.{/if}</li>
        <li><b>Choisis tes moteurs.</b> Whisper et llama.cpp font tout sur cet ordinateur, sans Internet ; Deepgram et OpenRouter passent par des services en ligne et demandent une clé : ils servent de dépannage quand l’ordinateur est trop lent. Au premier lancement, l’assistant de premier lancement (il s’ouvre sur l’Accueil) mesure ton ordinateur et propose la chaîne qui lui convient.</li>
        <li><b>Dicte.</b> Clique dans un document, maintiens <b>{dictate}</b>, dis une phrase, relâche : elle s’écrit.</li>
      </ol>
      <div class="links">
        {@render go('Installer les programmes et modèles', 'engines', 'install-les-programmes')}
        {@render go('Les moteurs', 'engines', 'moteurs')}
        {@render go('La touche et le micro', 'dictate', 'dictee')}
        {@render go('Accueil', 'dashboard')}
      </div>
      <p>La fenêtre a onze pages, rangées en quatre groupes dans le menu de gauche : <b>Utiliser</b> (Accueil, Historique), <b>Ma dictée</b> (Dicter, Style d’écriture, Dictionnaire, Commandes vocales), <b>Configurer</b> (Moteurs et modèles, Profil, Apparence, Données et système) et <b>Avancé</b> (Mesures et essais) ; l’<b>Aide</b> est en bas. Chaque carte se replie d’un clic sur son titre (le pli est retenu) et son bouton « ? » ouvre la section de l’Aide qui la concerne. Apparence : thème clair, sombre ou automatique (celui du système), langue de l’interface, et cases « Logo animé » et « Onde animée de l’Accueil » (carte « Animations » : le curseur du logo clignote lentement, l’onde de l’Accueil ondule ; décochées, ou si le système réduit les animations, ils restent fixes). L’Accueil te salue par ton prénom : par défaut celui du compte de l’ordinateur (sous Windows, le nom de connexion), modifiable dans Profil, carte « Prénom et genre » (laisse vide pour reprendre celui du compte).</p>
      {@render tip('Pour vérifier le micro et voir ce que Whisper entend, lis une phrase du banc de dictée (Mesures et essais) : elle montre le niveau du micro avant d’aller dicter dans une vraie appli.')}
      <div class="links"><button class="go" onclick={() => nav.openAssistant()} title="Ouvrir l’assistant sur l’Accueil">→ Relancer l’assistant de premier lancement</button></div>
    </div>
    {/if}
    {#if show('dictate')}
    <div class="sec" data-help="dictate" hidden={hideSec('dictate')}>
      <h2>Dicter</h2>
      <p>Maintiens <b>{dictate}</b> tout le temps où tu parles ; au relâchement, Scriibe transcrit, met au propre et colle. Parle naturellement : les « euh », les reprises et les répétitions sont retirés pour toi (sauf en mode Littéral, ou si le moteur de mise au propre est « Aucune »).</p>
      {@render example('euh, le rendez-vous est à dix heures, non pardon, à onze heures', 'Le rendez-vous est à 11 h.', 'Une reprise (« non pardon », « enfin ») ne garde que la version corrigée.')}
      {@render example('est-ce que tu peux m’envoyer le devis avant vendredi midi', 'Est-ce que tu peux m’envoyer le devis avant vendredi midi ?', 'Une question ou une demande reste une question : Scriibe l’écrit, il n’y répond pas (voir « Problèmes fréquents » si cela arrive).')}
      <h3>Traduire en dictant</h3>
      <p>{#if translate}Ajoute <b>{translate}</b> pendant la dictée{:else}Sur ce système, aucune touche de traduction n’est réglée d’office : choisis-la dans Dicter (« Touche tenue en plus pour traduire »), puis maintiens-la pendant la dictée{/if} : tu parles en français, le texte est collé en <b>{language}</b>. La langue se choisit dans Dicter (« Traduire vers »), la touche aussi (« Touche tenue en plus pour traduire »).</p>
      {@render example('tu peux me rappeler demain matin', 'Can you call me back tomorrow morning?', 'Ici en anglais.')}
      <p>La traduction passe toujours par le moteur de mise au propre, même en Littéral : avec OpenRouter, le texte part alors en ligne. Sans moteur (« Aucune »), {#if translate}{translate} ne traduit pas{:else}la traduction ne marche pas{/if} : le texte reste en français. <i>Pourquoi :</i> c’est le modèle qui traduit, en un seul appel avec la mise au propre ; sans modèle, rien ne peut le faire.</p>
      {@render tip('Langue de l’interface et langue dictée sont deux réglages différents. La première change les textes de Scriibe ; la seconde (Dicter → « Langue dictée ») dit en quelle langue tu parles : c’est celle que Whisper écoute, et celle des phrases du Banc d’essai et de l’essai d’un mode. Si tu dictes en français avec une interface en anglais, laisse « Français » ; pour essayer le banc en anglais, choisis « Anglais », puis remets « Français » ensuite, sinon Whisper transcrira ta voix en anglais. Si tu dictes en espagnol, choisis « Espagnol » : Whisper écoute l’espagnol et la mise au propre suit une consigne en espagnol (« ¿ » et « ¡ » compris) ; « Plusieurs langues » garde la consigne en français. Les phrases du banc restent en français.')}
      <h3>Mains libres</h3>
      <p>Pour dicter sans tenir la touche : Dicter → « Mains libres » (coché, c’est coupé au départ). Un <b>appui court</b> sur <b>{dictate}</b> (moins de 0,4 s) lance l’écoute et tu peux relâcher ; un <b>second appui</b> l’arrête, et Scriibe transcrit, met au propre et colle comme d’habitude. <b>Échap</b> annule l’écoute en cours : rien n’est transcrit ni collé. L’appui maintenu marche comme avant, que le mode soit coché ou non.</p>
      <p>Pendant l’écoute mains libres, tu peux taper ou changer de fenêtre : la dictée est collée là où tu es au second appui. Pour traduire, tiens la touche de traduction pendant le premier appui (court). Le mode ne s’applique pas à une combinaison de touches de modification seules (Maj gauche, Ctrl + Alt…), qui attend déjà un instant avant d’écouter pour ne pas gêner les raccourcis. <i>Pourquoi 0,4 s :</i> un appui maintenu de moins de 0,3 s est déjà ignoré comme un effleurement, donc un appui court ne coûte aucune dictée tenue.</p>
      {@render tip('Une dictée mains libres n’a pas de fin toute seule : pense au second appui (ou à Échap) avant de t’éloigner du micro.')}
      <h3>Choisir ses touches</h3>
      <p>Par défaut : <b>{defaultDictate}</b> pour dicter, <b>{defaultTranslate}</b> en plus pour traduire. Pour changer : Dicter → « Changer… », puis <b>appuie directement</b> sur la touche ou la combinaison voulue (par exemple {mac ? 'Option gauche + F9' : 'Ctrl gauche + F9, ou la touche Windows'}) et relâche tout : Scriibe la retient, et « Tester ma touche » vérifie qu’elle est bien reconnue.</p>
      <ul>
        <li>{#if mac}Possibles : Option, Commande (⌘), Fn, Ctrl, Maj, les touches de fonction (F1 à F20), Début, Fin, Page préc. et Page suiv. Pas possibles : les lettres, les chiffres, Espace, Entrée et les flèches. Sur la plupart des Mac, F1 à F12 demandent Fn en plus, sauf si les « touches de fonction standard » sont activées.{:else}Possibles : Ctrl, Alt gauche, Maj, la touche Windows, les touches de fonction, « &lt; &gt; » (à gauche de W), Pause, Inser… Pas possibles : les lettres, les chiffres, Espace et Entrée. Les flèches (sous Windows seulement : ailleurs elles défont la sélection visée par la commande) et AltGr (il sert à taper « @ » ou « € » sur un clavier AZERTY) sont possibles pour traduire et commander, pas pour lancer la dictée : on ne tape rien pendant une dictée. La touche de commande peut aussi être une combinaison de trois touches au plus (par exemple Ctrl droit + AltGr : la touche de dictée est déjà tenue, cela revient à AltGr).{/if}</li>
        {#if s?.key_choices?.length}<li><b>La liste complète sur cet ordinateur :</b> {s.key_choices.map((c) => c.label).join(', ')}. Dans « Changer… », une touche absente de cette liste est refusée ; une touche déjà prise (la dictée, la traduction) l’est aussi, avec le motif.</li>{/if}
        <li>{#if mac}<b>Des touches de modification seules</b> : Ctrl et Maj demandent de les tenir une fraction de seconde (0,3 s) avant que l’écoute commence ; Option, ⌘ et Fn écoutent tout de suite. <i>Pourquoi :</i> les raccourcis clavier (⌘C, Maj+lettre) appuient aussi sur Ctrl et Maj, et ne doivent pas ouvrir le micro.{:else}<b>Des touches de modification seules</b> (Maj gauche, Windows, Ctrl + Alt…) : il faut les tenir une fraction de seconde (0,3 s) avant que l’écoute commence. <i>Pourquoi :</i> les raccourcis clavier (Ctrl+C, Maj+lettre, Windows+E) les appuient aussi, et ne doivent pas ouvrir le micro.{/if}</li>
        {#if !mac}<li><b>Alt gauche et Windows</b> ouvriraient d’ordinaire le menu de l’appli ou le menu Démarrer au relâchement, et le collage perdrait le focus : Scriibe glisse une touche sans effet pendant l’appui pour l’éviter.</li>{/if}
        <li>Une touche ordinaire de la combinaison (F9, « &lt; &gt; ») n’écrit rien dans l’appli pendant la dictée.</li>
        <li>{#if mac}<b>La touche Fn</b> est proposée sur Mac, mais n’a pas encore été essayée comme touche de dictée : si « Changer… » ne reçoit rien en l’appuyant, choisis une autre touche.{:else}<b>La touche Fn</b> n’est pas vue par {linux ? 'Linux' : 'Windows'} sur la plupart des portables : le clavier la gère lui-même. Si « Changer… » ne reçoit rien en l’appuyant, c’est le cas ; choisis une autre touche.{/if}</li>
      </ul>
      <h3>Bon à savoir</h3>
      <ul>
        <li>Une <b>autre touche</b> pendant l’appui (par exemple {dictate} + une lettre) annule la dictée : c’est un raccourci, pas une dictée. <i>Pourquoi :</i> {copyKey} ne doit pas ouvrir le micro pour rien.</li>
        <li>Une dictée de <b>trois mots ou moins</b> est collée sans passer par le modèle, en mode Simple (hors traduction) : c’est plus rapide, mais un « euh » y reste.</li>
        <li>Ce que tu avais copié <b>revient dans le presse-papiers</b> après le collage (réglable). <i>Pourquoi :</i> Scriibe passe par le presse-papiers pour coller, et ne doit pas te le prendre. Seul le texte est remis : une image ou des fichiers copiés avant la dictée sont perdus.</li>
        <li><b>« Mettre en pause la musique ou la vidéo »</b> (Dicter, coupé au départ) : une vidéo ou une musique qui joue s’arrête quand tu maintiens la touche et reprend quand tu relâches. Scriibe regarde quelles applis sortent du son. Un lecteur qui a sa fenêtre (VLC, Spotify…) reçoit la commande Lecture/Pause directement ; les navigateurs la reçoivent par la touche Lecture/Pause du clavier. {#if mac}<b>Avec Chrome</b>, Chrome garde le son « ouvert » une dizaine de secondes après la pause d’une vidéo : pour ne pas relancer une vidéo déjà arrêtée, Scriibe demande à Chrome si une page lit vraiment quelque chose, puis arrête et relance lui-même la vidéo par la page (la touche du clavier n’arrête pas toujours YouTube). Pour cela, une fois : dans Chrome, menu Présentation → Développeur → « Autoriser JavaScript provenant d’Apple Events », puis accepter la demande de macOS « Scriibe veut contrôler Google Chrome ». Sans cela, une vidéo mise en pause depuis moins de dix secondes peut repartir pendant la dictée. {/if}Si cette touche lance une autre appli que celle qui jouait, Scriibe l’annule. Pendant un appel (Teams, Meet, Zoom…), Scriibe ne touche à rien, et si tu lances autre chose pendant la dictée, il ne relance pas l’ancien média. <i>Pourquoi :</i> interrompre un appel ou relancer le mauvais lecteur serait pire que de laisser jouer.</li>
        <li>{#if linux}Sous Linux, il n’y a pas encore d’icône : la page de Scriibe s’ouvre dans le navigateur, et « Quitter Scriibe » (dans la page) arrête le programme.{:else}Le <b>menu de l’icône</b>, {trayNear}, ouvre la fenêtre, le dossier des données et le journal, ou quitte Scriibe.{/if}</li>
        <li><b>Une sélection</b> est remplacée par la dictée : si un mot ou un groupe de mots est sélectionné quand tu relâches la touche, le texte dicté prend sa place <b>sans majuscule au début ni point, virgule ou point-virgule à la fin</b>, puisqu’il s’insère au milieu d’une phrase (le « ? », le « ! » et les points de suspension restent ; les noms de ton dictionnaire et les sigles gardent leur majuscule). <i>Pourquoi :</i> Whisper met une majuscule et un point à chaque dictée, ce qui ne va pas au milieu d’une phrase. {#if mac}Scriibe envoie un ⌘C pour savoir si un texte est sélectionné et remet aussitôt ton presse-papiers.{:else}Cela ne marche pour le moment que sur Mac.{/if}</li>
      </ul>
      <div class="links">{@render go('Dicter', 'dictate', 'dictee')}</div>
    </div>
    {/if}
    {#if show('modes')}
    <div class="sec" data-help="modes" hidden={hideSec('modes')}>
      <h2>Style d’écriture</h2>
      <p>Le mode décide de ce que devient ton texte. Tous gardent tes informations et tes questions, et ne doivent jamais répondre à ce que tu dictes (un garde-fou y veille) ; les modes qui reformulent changent le ton, et Courrier vouvoie le destinataire.</p>
      {@render example('bon ben j’ai regardé le devis que tu m’as envoyé et franchement ça me va sauf le prix de la livraison', 'J’ai regardé le devis que tu m’as envoyé et franchement ça me va, sauf le prix de la livraison.', 'Simple : retire les « euh », ponctue, garde tes mots.')}
      {@render example('bon ben j’ai regardé le devis que tu m’as envoyé et franchement ça me va sauf le prix de la livraison', 'J’ai examiné le devis que tu m’as adressé et, franchement, cela me convient, à l’exception du coût de la livraison.', 'Soutenu : reformule dans un français soigné.')}
      {@render example('est-ce que tu as pensé à réserver le restaurant pour l’anniversaire de maman', 'Tu as pensé à réserver le resto pour l’anniv de maman ?', 'Un mode personnel « SMS », avec trois exemples.')}
      <ul>
        <li><b>Littéral</b> : aucun modèle, seulement les signes dictés, le dictionnaire et la typographie.</li>
        <li><b>Simple</b> (par défaut), <b>Soutenu</b>, et quatre modes professionnels : sophrologie, informatique et IA, courrier administratif, commercial.</li>
        <li><b>Apaisé (CNV)</b> : pour les échanges tendus (WhatsApp, réseaux sociaux). Il réécrit en communication non violente : les faits sans jugement, ton ressenti et ton besoin à la première personne, puis une demande claire posée comme une question. Il réécrit librement : relis le texte avant d’envoyer, et vérifie qu’il n’invente rien que tu n’as pas dit.</li>
      </ul>
      <h3>La fidélité à ta dictée</h3>
      <p>Après la réponse du modèle, un garde-fou vérifie qu’il est resté fidèle à tes mots ; sinon, ton texte brut est collé et le message « Reformulation écartée » s’affiche. Chaque mode a un cran de fidélité, et tu peux le choisir pour Simple (Style d’écriture) et pour tes modes personnels :</p>
      <ul>
        <li><b>Littéral</b> : au moins 90 % de tes mots gardés. Seules la ponctuation et de petites corrections passent.</li>
        <li><b>Léger</b> (Simple par défaut) : au moins 75 % de tes mots gardés sur une dictée de huit mots ou plus. Les mots de commande dictés (« parenthèse », « deux points », « retour à la ligne ») ne comptent pas.</li>
        <li><b>Reformulé</b> : le texte doit rester proche de ta dictée, mais les mots peuvent changer (modes Soutenu et professionnels). Pour Simple, ce cran desserre seulement le contrôle : la consigne reste « garde tes mots ».</li>
        <li><b>Libre</b> : la part de mots gardés n’est plus contrôlée (mode Apaisé). La longueur, la question qui reste une question, les signes dictés et l’absence de « Oui, » ou « Voici » en tête restent contrôlés.</li>
      </ul>
      <p>Pour que les modes qui réécrivent accordent ce qui te concerne (« je me sens délaissé » ou « délaissée »), indique ton genre dans Dicter : « Masculin » ou « Féminin ». Par défaut (« Non précisé »), rien n’est demandé au modèle, qui devine. Simple et Littéral gardent tes mots et n’en tiennent pas compte.</p>
      <h3>Créer ton mode</h3>
      <ol class="steps">
        <li>Style d’écriture → « Mes modes » : un nom, une consigne (« Écris comme un SMS court et amical »).</li>
        <li>Choisis la fidélité à ta dictée : Littéral et Léger gardent tes mots avec la consigne en plus ; Reformulé et Libre réécrivent dans le style, comme les modes métiers.</li>
        <li>Ajoute deux ou trois <b>exemples</b> : une dictée telle que tu la dirais, et le texte que tu attends. Ce sont eux qui donnent vraiment le style.</li>
        <li>Choisis-le dans la liste, puis dicte un texte pour vérifier que les questions restent des questions et que les reprises sont corrigées.</li>
      </ol>
      {@render tip('Avec un petit modèle sur un ordinateur ordinaire, une consigne seule change peu le texte : mesuré sur Mac, un mode « SMS » sans exemples écrivait comme Simple, et avec trois exemples il écrivait « resto » et « anniv ». Les exemples comptent plus que la consigne.')}
      <h3>Exporter un mode</h3>
      <p>Pour sauvegarder un mode personnel ou le donner à quelqu’un : Style d’écriture → « Mes modes » → « Exporter » sur la ligne du mode. Scriibe montre ce qui va partir (le mode, sa consigne, son cran de fidélité, ses exemples), te laisse retirer les exemples en décochant « Inclure les exemples », puis ouvre la boîte « Enregistrer sous » du système pour que tu choisisses le dossier et le nom. {#if linux}Sous Linux, où cette boîte n’existe pas encore, le fichier est placé dans le dossier Documents (ou à défaut ton dossier personnel) et son emplacement est affiché. Un fichier qui existe déjà n’est jamais écrasé.{/if}</p>
      <p>Le fichier a l’extension <b>.scriibe.json</b>. C’est du texte lisible, que tu peux ouvrir dans un éditeur. <b>Il n’est pas chiffré</b> et la consigne ou les exemples peuvent contenir du texte personnel (noms, adresses, phrases réellement dictées) : relis-le avant de l’envoyer. Il ne contient jamais tes clés d’accès, ton historique ni tes autres réglages. Le nom du fichier ne reprend que le nom du mode et le jour, sans l’heure.</p>
      <h3>Importer un mode</h3>
      <p>Pour reprendre un mode exporté (le tien, ou celui de quelqu’un d’autre) : Style d’écriture → « Mes modes » → « Importer un mode… », puis choisis le fichier <b>.scriibe.json</b> dans la boîte qui s’ouvre. Sous Linux, où cette boîte n’existe pas encore, Scriibe te demande d’écrire le chemin du fichier.</p>
      <p>Scriibe contrôle le fichier avant tout : taille (1 Mo au plus), format, version, nombre de modes (50 au plus), longueur des textes, cran de fidélité valide. Un fichier refusé est expliqué par un message clair et <b>ne change rien</b>. Sinon, un aperçu liste les modes du fichier, avec leur cran et leur nombre d’exemples ; tu peux en décocher. <b>Rien n’est modifié tant que tu n’as pas cliqué sur « Importer ».</b></p>
      <p>Un import <b>ajoute</b> : il n’écrase jamais un de tes modes sans que tu le demandes. Si un mode porte déjà le même nom, l’aperçu te laisse choisir, mode par mode : « l’ajouter sous le nom… » (par défaut, avec un numéro : « SMS 2 », puis « SMS 3 »…) ou « remplacer le mode existant » (la consigne, le cran et les exemples actuels sont alors remplacés ; le mode garde sa place, et reste choisi s’il l’était). Les modes importés n’en changent aucun autre réglage, et ne deviennent jamais le mode en cours tout seuls.</p>
      {@render tip('La consigne d’un mode importé n’est qu’un texte donné au modèle : elle n’exécute rien. Mais si le fichier vient de quelqu’un d’autre, relis la consigne et les exemples avant de t’en servir.')}
      <h3>Choisir les modes du menu de l’icône</h3>
      <p>Dans Style d’écriture, chaque mode a une case « Afficher dans le menu de l’icône ». Au départ, tous sont cochés. Décoche un mode pour le retirer du menu de l’icône, y compris s’il est en cours : il reste alors le mode utilisé, sans coche dans le menu, jusqu’à ce que tu en choisisses un autre. Le mode n’est ni supprimé ni caché ailleurs : tu le retrouves dans cette page et tu peux le choisir ici. Au moins un mode reste toujours affiché (la dernière case ne se décoche pas). Ce choix est gardé quand tu quittes Scriibe.</p>
      <h3>Dictées longues</h3>
      <p>Plus tu parles longtemps, plus l’attente après le relâchement s’allonge : la transcription, puis la mise au propre par le modèle. Sur un ordinateur sans carte graphique, avec un petit modèle, une dictée d’une demi-minute peut mettre plus de dix secondes à se mettre au propre.</p>
      <p>Trois leviers. Le <b>mode Littéral</b> colle ce que Whisper a entendu, sans appeler le modèle (le dictionnaire, les signes dictés et la typographie s’appliquent quand même). Le réglage <b>« Sauter la mise au propre au-delà de »</b> (Style d’écriture, sous « Sauter la mise au propre quand Whisper rend déjà un texte propre ») fait la même chose, mais seulement pour les prises plus longues que 20, 30, 45 ou 60 secondes, et jamais pour une traduction ; « Jamais » est le choix de départ. Enfin les moteurs (Moteurs et modèles) : llama.cpp avec Vulkan accélère la mise au propre, whisper.cpp avec CUDA (bêta) la transcription, quand la carte graphique le permet.</p>
      {@render tip('Quand une mise au propre dure 8 secondes ou plus, la pastille te le dit une fois par lancement et indique où régler.')}
      <div class="links">{@render go('Les modes', 'style', 'modes-groupe-0')}</div>
    </div>
    {/if}
    {#if show('dictionary')}
    <div class="sec" data-help="dictionary" hidden={hideSec('dictionary')}>
      <h2>Dictionnaire</h2>
      <p>Le dictionnaire apprend à Scriibe tes mots à toi, et les signes se dictent à voix haute.</p>
      <h3>Signes dictés</h3>
      {@render example('le colis ouvrez la parenthèse le gros fermez la parenthèse est arrivé point à la ligne merci encore', 'Le colis (le gros) est arrivé.\nMerci encore.', 'Les variantes sont reconnues : « ouvre » ou « ouvrez », « ferme » ou « fermez », « retour à la ligne », « nouveau paragraphe »…')}
      <p>« À la ligne » dit seul coupe aussi la ligne (« merci beaucoup, à la ligne, cordialement »), à condition d’être isolé par de la ponctuation : au début de la dictée, ou entre virgules ou points, ce que Whisper écrit quand tu marques une pause. Dans une phrase, il reste du texte : « aller à la ligne 5 », « arrivé à la ligne d’arrivée ». Devant un début de liste (« ma liste à la ligne tiret du lait »), « à la ligne » compte aussi sans ponctuation. Ailleurs, « retour à la ligne » est plus sûr : il marche même sans pause. <i>Pourquoi :</i> « à la ligne » est aussi une expression ordinaire ; sans ces règles, Scriibe couperait tes phrases au mauvais endroit.</p>
      {@render tip('Les signes dépendent de ce que Whisper entend. Un modèle plus petit ou un micro faible entend parfois « ouvrait » à la place de « ouvrez » : la conversion ne se déclenche alors pas. Dis les signes distinctement, ou ajoute une correction automatique pour la variante entendue.')}
      {@render example('El precio abre paréntesis sin IVA cierra paréntesis es bajo punto y aparte gracias', 'El precio (sin IVA) es bajo.\nGracias', 'En espagnol (langue dictée « Espagnol » ou « Plusieurs langues »), les signes se disent en espagnol : « abre » et « cierra » paréntesis, comillas, corchete, llave, interrogación, exclamación ; « punto y aparte », « punto y seguido », « punto y coma », « dos puntos », « puntos suspensivos » ; « nueva línea », « nuevo párrafo » ; « arroba », « punto com », « barra diagonal », « guion bajo ».')}
      <p>Les signes espagnols ne marchent qu’en dictée « Espagnol » ou « Plusieurs langues » ; la liste est dans Dictionnaire, carte « Signes dictés ». « guion » en début de ligne met une puce ; entre deux mots, c’est un trait d’union (« franco guion alemán » → franco-alemán) ; « el guion de la película » reste du texte. <i>Pourquoi :</i> « punto », « coma » ou « barra » seuls ne sont jamais des signes, car Whisper met la ponctuation lui-même.</p>
      <h3>Listes</h3>
      {@render example('les courses retour à la ligne tiret du lait retour à la ligne tiret du pain', 'Les courses\n- du lait\n- du pain', '« tiret » ou « puce » en début de ligne donne un tiret. Pour une liste numérotée : « point 1 », « point 2 »… (en lettres, « point un, » avec une pause) ou « numéro suivant » pour passer au numéro d’après.')}
      <p>Ces mots ne comptent qu’au début d’une ligne, c’est-à-dire au début de la dictée ou après un saut de ligne (« retour à la ligne », « point à la ligne », « nouveau paragraphe ») : « il a mis un tiret entre les deux mots » reste une phrase ordinaire. Mais une ligne qui commence par « Point 3 du contrat » devient « 3. du contrat » : c’est le prix de la dictée à la voix. « Tirer », « tirez », « tiré » ou « tirée », que Whisper entend parfois à la place de « tiret », comptent aussi, mais seulement après un saut de ligne. Pas en dictée anglaise ni après une traduction.</p>
      <h3>Mes mots</h3>
      <p>Noms, marques, jargon (« Claude Code », le nom d’un client) : ajoutés ici, ils sont donnés comme <b>indices</b> à la transcription et au modèle, et donc mieux reconnus. Pour une écriture certaine, ajoute aussi une correction automatique : un indice aide, il ne garantit rien.</p>
      <h3>Corrections automatiques</h3>
      <p>Un mot entendu est remplacé par celui que tu choisis : utile pour un mot toujours mal entendu (« cloud code » → « Claude Code »), ou pour un signe à toi (« trois points d’exclamation » → !!!). La correction s’applique toujours, à chaque dictée.</p>
      <h3>Ajouter une liste d’un coup</h3>
      <p>Carte « Mots à écrire exactement » → « Ajouter une liste de noms ou de termes… » : colle ta liste, un nom ou un terme par ligne (ou séparés par des points-virgules ; sur une seule ligne, des virgules suffisent). Les puces et les numéros de tête sont retirés. Scriibe compte ce qui va être ajouté et <b>ignore</b> les doublons (ceux de ta liste et ceux qui sont déjà dans ton dictionnaire, majuscules et espaces ignorés), les entrées de plus de 100 signes et ce qui dépasserait 1 000 mots. Rien n’est ajouté avant que tu cliques sur « Ajouter la liste ». <i>Pourquoi :</i> les mots sont donnés au modèle de mise au propre à chaque dictée, une liste trop longue l’alourdirait.</p>
      <h3>Corriger aussi le mot d’origine</h3>
      <p>Sélectionne un mot dans n’importe quelle appli et dis « ajouter au dictionnaire » : la carte « Corrections » s’ouvre avec ce mot dans « Entendu ». La case « Corriger aussi le mot dans le texte d’origine » (cochée au départ) remplace aussi le mot là où tu l’avais sélectionné, dès que tu valides « Écrit ». Scriibe revient à cette appli, relit la sélection et ne colle que si c’est <b>toujours le même texte</b> : si tu as cliqué ailleurs, tapé, changé de sélection ou fermé l’appli, rien n’est collé et la raison s’affiche (la pastille la dit aussi). Le remplacement est un collage : un seul {mac ? '⌘Z' : 'Ctrl+Z'} le défait. Le mot reste dans le dictionnaire dans tous les cas, et la demande expire au bout de 10 minutes. {#if linux}<b>Non disponible sous Linux</b> : Scriibe ne sait pas encore y lire la sélection.{/if}</p>
      <h3>Exporter et importer le dictionnaire</h3>
      <p>Pour sauvegarder ton vocabulaire, le reprendre sur un autre ordinateur ou le donner à quelqu’un : page Dictionnaire → carte « Exporter et importer le dictionnaire » → « Exporter… ». Scriibe montre ce qui va partir (tes mots et tes corrections, que tu peux relire et décocher par catégorie), puis ouvre la boîte « Enregistrer sous » du système. {#if linux}Sous Linux, où cette boîte n’existe pas encore, le fichier est placé dans le dossier Documents (ou à défaut ton dossier personnel). Un fichier qui existe déjà n’est jamais écrasé.{/if} Le fichier <b>.scriibe.json</b> n’est pas chiffré : relis-le avant de le partager.</p>
      <p>Pour reprendre un fichier : « Importer… », puis choisis-le dans la boîte qui s’ouvre (sous Linux, écris son chemin). Scriibe refuse ce qui n’est pas un dictionnaire Scriibe ou qui est trop gros, puis montre un aperçu : ce qui est nouveau (coché), ce qui est déjà dans ton dictionnaire, et les corrections dont le « entendu » existe déjà avec un autre « écrit ». <b>Un import ajoute et ne remplace jamais</b> : tes mots et tes corrections en place restent tels quels, et rien n’est modifié avant que tu cliques sur « Importer ». Relis les corrections d’un fichier venu de quelqu’un d’autre : une correction remplace un mot par un autre dans toutes tes dictées.</p>
      <h3>Corriger ou nettoyer le dictionnaire</h3>
      <p>Chaque mot et chaque correction se modifie sur place (clique dans la ligne, change le texte, un champ vidé retire l’entrée) ; le × retire la ligne. Les champs « Filtrer » cherchent dans la liste et les boutons de tri la rangent de A à Z. Pour travailler beaucoup d’entrées d’un coup (filtres, tris, regroupements), carte « Modifier dans un tableur » : « Exporter en CSV… » donne un fichier à ouvrir dans Excel, Numbers ou LibreOffice (colonnes Catégorie, Entendu, Écrit) ; une fois modifié et enregistré en CSV, « Reprendre le CSV modifié… » montre ce qui change (retiré, modifié, ajouté) et <b>remplace</b> ton dictionnaire seulement après ton accord.</p>
      <h3>Adresses e-mail : règle ton dictionnaire</h3>
      <p>Whisper entend mal les adresses : il efface souvent « arobase » et « gmail », ou écrit ton nom autrement (« jean point dupont point com »). Les signes ne peuvent pas le deviner. Dicte en détachant bien chaque mot (« jean arobase gmail point com »), et pour <b>ta propre adresse</b>, ajoute une correction : « Entendu » ce que Whisper écrit (relis-le dans l’historique), « Écrit » ton adresse complète. Ajoute de la même façon plusieurs « Entendu » pour « @ » (« arobase », « aro base », « a rond »…) et, si Whisper écrit ton nom autrement, une correction pour ton nom : le dictionnaire se règle au fil de l’eau, avec tes propres erreurs d’écoute.</p>
      <div class="links">{@render go('Ouvrir le dictionnaire', 'dictionary')}</div>
    </div>
    {/if}
    {#if show('commands')}
    <div class="sec" data-help="commands" hidden={hideSec('commands')}>
      <h2>Commandes vocales</h2>
      <p>Quand du texte est sélectionné, une phrase dite seule (rien d’autre dans la dictée) agit sur lui au lieu d’être collée. Sans sélection, ou avec d’autres mots autour, la phrase reste du texte ordinaire. Ni le texte sélectionné ni la commande ne sont gardés dans l’historique.</p>
      <p><b>La touche de commande.</b> Tiens <b>{command}</b> en plus de la touche de dictée : ce que tu dis est alors une commande, <b>jamais du texte collé</b>. Elle marche même si l’interrupteur des commandes est coupé, et les commandes ci-dessous marchent aussi sous cette touche. Si ce que tu dis n’est pas une commande, Scriibe le dit sur la pastille et <b>ne colle rien</b> : « Commande inconnue », « Commande non reconnue » (la phrase ressemble à une commande : essaie de la redire), « Commande trop longue » (plus de 25 mots) ou « Aucune sélection ». Une dictée prise par mégarde sous cette touche disparaît donc sans trace, et rien n’entre dans l’historique. La commande l’emporte sur la traduction. Pour changer la touche : Commandes vocales, « Touche tenue en plus pour dicter une commande ».{#if linux} Sous GNOME (Wayland), c’est un troisième raccourci de GNOME, au même endroit que les deux autres.{/if} <i>Pourquoi :</i> une touche à part évite qu’une phrase dictée normalement déclenche une action par erreur.</p>
      <ul>
        <li><b>Ajouter au dictionnaire</b> : « ajouter au dictionnaire » ouvre la page Dictionnaire avec le texte sélectionné (un mot ou une expression, sur une ligne, 80 signes au plus) dans « Entendu » ; la case « Corriger aussi le mot dans le texte d’origine » le remplace aussi dans l’appli où tu l’avais sélectionné (voir « Corriger aussi le mot d’origine » dans Dictionnaire).</li>
        <li><b>Caractères autour</b> : « entre parenthèses », « entre guillemets » (« » en français, " " en anglais), « entre crochets » ou « entre accolades » entourent la sélection ; un seul ⌘Z l’annule (sur Mac, dans Chrome et ses dérivés, où le texte est tapé, il en faut plusieurs). Sans sélection lisible (l’appli ne la rend pas, ou elle a disparu après un ⌘Z), la commande porte sur la <b>dernière dictée collée</b> si elle date de moins de 2 minutes et que tu es dans la même appli : Scriibe l’annule d’un ⌘Z puis colle le texte entouré. N’annule donc pas toi-même avant, et sélectionne à la main si tu as tapé entre-temps.</li>
        <li><b>Gras, italique, souligné</b> : « mettre en gras », « mettre en italique », « mettre en souligné » appuient le raccourci de l’appli (⌘B, ⌘I, ⌘U sur Mac, modifiables). Scriibe n’écrit pas de Markdown : il se sert de l’appli.</li>
        <li><b>Mes commandes</b> : dans la page « Commandes vocales », donne un titre, une phrase et un raccourci de l’appli (par exemple ⌘⇧X) : dire la phrase appuie ce raccourci, avec ou sans texte sélectionné selon ton choix. « Exporter mes commandes… » les enregistre dans un fichier <b>.scriibe.json</b> (non chiffré) ; « Importer des commandes… » montre d’abord un aperçu et <b>ajoute sans jamais remplacer</b> : un titre déjà pris reçoit un numéro, une phrase déjà utilisée par une autre commande est écartée, et une commande au raccourci illisible n’est pas importée. Relis un fichier venu de quelqu’un d’autre : une commande appuie un raccourci de l’appli.</li>
        <li><b>Recherches sur internet</b> : <b>sous la touche de commande seulement</b>, « nouvelle recherche Google », « … YouTube », « … Wikipédia » ou « … DuckDuckGo » suivi de ce que tu cherches ouvre la recherche dans ton navigateur (Wikipédia s’ouvre en français, en anglais ou en espagnol selon la langue de la phrase dite ; en espagnol : « nueva búsqueda en Google »…). Dite sans la touche, la phrase reste du texte collé. Dans la page « Commandes vocales », carte « Commandes intégrées », tu peux changer les phrases et ajouter tes propres sites : une adresse en <b>https://</b> avec <b>{'{q}'}</b> à l’endroit où va le texte cherché ; le nom du site doit être fixe (pas de <b>{'{q}'}</b> avant le premier /). Scriibe n’envoie rien lui-même : l’adresse s’ouvre dans ton navigateur par défaut, et ce qui est dit n’y entre qu’encodé. Ni le texte cherché ni le nom du site ne sont gardés dans l’historique ni dans le journal. Si la phrase n’est pas comprise, la pastille dit « Site de recherche inconnu » ou « Rien à chercher ». Tes sites partent avec l’utilisateur (case « Sites de recherche vocale ») mais sont <b>décochés à l’import</b> : relis l’hôte de chacun, car un site importé s’ouvre quand tu dis sa phrase.</li>
        <li><b>Extraits</b> : <b>sous la touche de commande seulement</b>, une phrase que tu as choisie (par exemple « insérer mon adresse email ») colle un texte que tu as écrit (plusieurs lignes permises, 5 000 signes au plus). Dans la page « Commandes vocales », carte « Mes extraits » : un nom, une ou plusieurs phrases, le texte. La phrase doit être <b>toute</b> ce que tu dis (un mot seul suffit). L’extrait est collé <b>tel quel</b> : ni modèle, ni dictionnaire, ni typographie ; il n’entre <b>jamais</b> dans l’historique ni dans les statistiques, et le journal n’en garde que le numéro et la longueur. Ton presse-papiers d’avant est <b>toujours remis</b> (même si « Remettre le presse-papiers d’avant après le collage » est décoché) et l’extrait est marqué « à ne pas garder » pour l’historique du presse-papiers de Windows (Win+V) et les gestionnaires de presse-papiers du Mac. Si le collage échoue (par exemple l’autorisation Accessibilité manque), l’extrait reste dans le presse-papiers et la pastille te le dit. Dite sans la touche, la phrase reste du texte collé. Tes extraits partent avec l’utilisateur (case « Extraits vocaux »), mais ils sont <b>décochés à l’export comme à l’import</b> : un extrait peut contenir une adresse ou un IBAN, et le fichier le contiendrait en clair ; à l’import, la page montre le texte de chacun avant que tu le coches.</li>
        <li><b>Applications</b> : <b>sous la touche de commande seulement</b>, une phrase que tu as choisie (par exemple « ouvre le navigateur ») ouvre une application installée sur cet ordinateur. Dans la page « Commandes vocales », carte « Mes applications » : tu choisis l’application dans la liste de celles qui sont installées, puis ta phrase (un mot seul suffit ; elle doit être <b>toute</b> ce que tu dis). <b>Seules les applications de cette liste</b> peuvent s’ouvrir, et rien d’autre : aucune commande, aucun script, aucune option. À chaque fois, Scriibe relit la liste des applications installées et n’ouvre que celle-là ; une application désinstallée depuis le choix donne « Application introuvable ». La pastille dit « Ouverture de l’application » ; le journal n’en garde que le numéro (jamais le nom). Cette liste <b>reste sur cet ordinateur</b> : elle n’est ni exportée avec l’utilisateur ni restaurée depuis une sauvegarde d’un autre système. Sous Windows, ce sont les raccourcis du menu Démarrer (les applications du Store sans raccourci n’y sont pas). Dite sans la touche, la phrase reste du texte collé.</li>
        <li><b>Nouveau mail</b> : <b>sous la touche de commande seulement</b>, « nouveau mail » (ou « nouveau courriel », « new email ») ouvre un message vierge dans ta messagerie par défaut ; « nouveau mail réunion de lundi » préremplit l’<b>objet</b> (un « objet » ou « sujet » en tête est ôté). Rien n’est envoyé, et il n’y a <b>pas de destinataire</b> : Scriibe ne lit pas tes contacts, donc « nouveau mail à Marie » met « à Marie » en objet. L’objet fait 200 signes au plus, sur une seule ligne ; il n’entre jamais dans l’historique ni dans le journal. Dite sans la touche, la phrase reste du texte collé.</li>
        <li><b>Reformuler la sélection</b> : <b>sous la touche de commande seulement</b>, sélectionne un texte puis dis en quelques mots (25 au plus) ce que tu veux en faire : « cherche les fautes », « rends ça plus amical », « raccourcis », « traduis en anglais ». Une phrase qui n’est ni une commande ni proche d’une commande devient la <b>consigne</b> : le texte reformulé remplace la sélection, et un seul {mac ? '⌘Z' : 'Ctrl+Z'} rend l’original (il est collé, jamais tapé). La sélection ne part <b>que vers un moteur de mise au propre sur cet ordinateur</b> : llama.cpp, ou LM Studio et Ollama à l’adresse 127.0.0.1, localhost ou [::1]. Pour un moteur en ligne (OpenRouter) ou sur une autre machine (un LM Studio de la maison), coche « Autoriser l’envoi de la sélection à ce moteur » dans Commandes vocales, carte « Reformulation de la sélection » : cet accord vaut pour ce moteur, ce modèle et cette adresse, et <b>tombe dès que l’un des trois change</b>. Sans accord, rien n’est envoyé ni remplacé, et la pastille te renvoie au réglage. Si tu changes d’application avant que Scriibe ait lu la sélection, rien n’est lu ni envoyé. Si tu en changes pendant que le modèle travaille, le texte n’est pas collé dans la nouvelle : il est seulement copié (sans entrer dans l’historique du presse-papiers), et la pastille le dit. Reste dans la même fenêtre jusqu’au collage : Scriibe vérifie l’application, pas l’onglet ni le document. Si le modèle répond au lieu de réécrire (« Voici… », « Aucune faute », ou une adresse web, un courriel ou un numéro absents de ta sélection), rien n’est remplacé : « Reformulation impossible ». « Rien à changer » : le modèle a rendu le texte tel quel. La sélection fait 3 000 signes au plus. Ni la sélection, ni la consigne, ni le texte reformulé n’entrent dans l’historique ou le journal (seulement les longueurs, le moteur et la durée), et ton presse-papiers d’avant est remis, comme pour un extrait. Sans sélection, la consigne donne « Commande inconnue ». <i>Limite :</i> dans un éditeur de code, la copie sans sélection prend la ligne entière ; Scriibe la croit alors sélectionnée et la remplace.{#if linux} <b>Non disponible sous Linux</b> : Scriibe ne sait pas encore y lire la sélection (la pastille le dit).{/if}</li>
        <li><b>Désactiver une commande</b> : dans la page « Commandes vocales », chaque commande a son interrupteur « Active ». Décochée, elle n’est plus reconnue : <b>sans la touche de commande</b>, sa phrase redevient du texte collé ; <b>sous la touche</b>, la pastille dit « Commande désactivée » et rien n’est fait. Les phrases, les raccourcis et la commande elle-même restent là (tu peux toujours les modifier ou la supprimer) : il suffit de recocher pour la retrouver. L’interrupteur de toutes les commandes reste au-dessus et garde son rôle ; les interrupteurs de chaque commande sont conservés quand il est coupé. Ils suivent l’utilisateur (changer d’utilisateur change le jeu de commandes) et partent avec lui à l’export pour les commandes intégrées ; un ancien utilisateur sans ce réglage a toutes ses commandes actives.</li>
      </ul>
      {@render tip('Les phrases se changent dans la page « Commandes vocales » : deux mots au moins, et une phrase ne peut pas servir à deux commandes. Un interrupteur coupe toutes les commandes. Elles ne marchent pour l’instant que sur Mac.')}
      <div class="links">{@render go('Ouvrir les commandes vocales', 'commands')}</div>
    </div>
    {/if}
    {#if show('engines')}
    <div class="sec" data-help="engines" hidden={hideSec('engines')}>
      <h2>Moteurs et modèles</h2>
      <h3>Ce qui se passe entre ta voix et le texte</h3>
      <p>Quand tu relâches la touche, ta phrase passe par plusieurs étapes, chacune faite par quelqu’un (ou quelque chose) de différent :</p>
      <ol class="steps">
        <li><b>Le micro</b> enregistre ce que tu dis pendant que tu maintiens la touche. Rien d’autre : c’est un simple fichier de son.</li>
        <li><b>La transcription</b> (Whisper, ou Deepgram en ligne) écoute ce son et écrit les mots. C’est comme un sous-titreur : il entend, il n’interprète pas. Il écrit ce qu’il croit entendre, avec une ponctuation approximative, et il peut se tromper sur un nom propre ou un mot rare.</li>
        <li><b>Les corrections de texte</b> appliquent des règles fixes, sans modèle et sans attente : les signes dictés (« point à la ligne », « ouvrez la parenthèse »), les listes, et ton dictionnaire (« cloud code » → « Claude Code »).</li>
        <li><b>La mise au propre</b> est faite par un <b>modèle de langage</b> (llama.cpp sur cet ordinateur, ou OpenRouter en ligne). Lui comprend le sens : il retire les « euh » et les reprises, corrige la ponctuation, reformule si le mode le demande, et traduit si tu tiens la touche de traduction. Il suit la consigne du mode choisi, et un garde-fou vérifie qu’il n’a pas répondu à ta place ou inventé du texte.</li>
        <li><b>La typographie française</b> met les espaces avant « ? » ou « : », les « » et les apostrophes comme il faut, puis Scriibe <b>colle</b> le résultat là où est ton curseur.</li>
      </ol>
      {@render tip('Deux modèles différents travaillent donc l’un après l’autre : celui qui écoute (Whisper) et celui qui rédige (le modèle de mise au propre). Ils ne servent pas à la même chose, et on peut choisir l’un en local et l’autre en ligne.')}
      {@render tip('Deux mots à ne pas confondre : la « mise au propre » est le nettoyage automatique qui suit chaque dictée (l’étape ci-dessus, avec le mode choisi) ; la « reformulation » est la commande vocale sur une sélection, sous la touche de commande (« reformule en plus court »). Ce sont deux fonctions différentes.')}

      <h3>Un programme, un modèle : à quoi sert le choix ?</h3>
      <p>Chaque étape a deux morceaux. Le <b>programme</b> (<i>whisper-server</i>, <i>llama-server</i>) est le moteur : petit, il sait faire tourner un modèle. Le <b>modèle</b> est un gros fichier qui contient tout ce que l’intelligence artificielle a appris : c’est lui qui fait la qualité. Un même programme peut faire tourner des modèles très différents, d’où le choix.</p>
      <p>Choisir un modèle, c’est choisir un compromis entre quatre choses :</p>
      <ul>
        <li><b>La qualité.</b> Un gros modèle entend mieux (Whisper « small » plus que « base ») ou rédige mieux (un modèle de 3 milliards de paramètres plus qu’un de 0,5 milliard). Un petit modèle se trompe plus : un mot mal entendu, une phrase mal reformulée, une reprise « non pardon » non corrigée.</li>
        <li><b>La vitesse.</b> Un gros modèle fait plus de calculs, donc il met plus longtemps. Sur un portable sans vraie carte graphique, Whisper « small » prend plusieurs fois plus de temps que « base », et un modèle de rédaction de 3 milliards de paramètres met une dizaine de secondes par phrase. Un service en ligne répond en deux secondes environ, parce qu’il tourne sur des machines puissantes.</li>
        <li><b>La place et la mémoire.</b> Un modèle prend de quelques centaines de Mo à plusieurs Go sur le disque, et autant en mémoire quand il travaille. Une carte graphique de 2 Go ne tient pas un modèle de 2 Go : Scriibe bascule alors tout seul sur le processeur.</li>
        <li><b>La confidentialité et le coût.</b> En local, ta voix et ton texte restent sur l’ordinateur, et c’est gratuit. En ligne (Deepgram, OpenRouter), c’est rapide, mais ta voix ou ton texte part chez le service, et il faut une clé (souvent payante).</li>
      </ul>
      <p>Sans idée précise, laisse l’assistant choisir : il mesure ton ordinateur et propose la combinaison qui convient, avec les temps qu’on a vraiment mesurés. Tu peux le <b>relancer quand tu veux</b> (bouton ci-dessus, ou Moteurs et modèles) si tu changes d’ordinateur, de carte graphique ou d’avis. L’assistant ne se termine pas tant qu’un moteur et un modèle de transcription ne sont pas installés (sauf moteur en ligne avec sa clé) : il te dit ce qui manque. Si ton système est en espagnol, la langue de dictée est réglée sur « Espagnol » ; s’il n’est ni en français, ni en anglais, ni en espagnol, sur « multi » ; sur une machine puissante (carte graphique, 12 Go de mémoire), il propose le modèle Whisper « turbo ».</p>

      <h3>À quoi sert le champ « Carte graphique » ?</h3>
      <p>Il ne concerne que la <b>mise au propre avec llama.cpp</b> (il n’apparaît pas pour les autres moteurs, et ne change rien à la transcription de Whisper). Il dit à <i>llama-server</i> sur quel matériel faire tourner le modèle. <b>Automatique</b> laisse llama.cpp décider, et Scriibe repasse seul sur le processeur si le modèle ne tient pas dans la mémoire de la carte. <b>Processeur seulement</b> force le processeur. « Lister les cartes » montre celles que <i>llama-server</i> sait utiliser. C’est utile sur un portable qui a deux cartes (une intégrée, une dédiée) quand le choix automatique tombe mal, ou quand le modèle est trop gros pour la carte.{#if mac} Sur Mac, llama.cpp utilise la carte du Mac (Metal) de lui-même : le réglage Automatique suffit presque toujours.{:else if linux} Sous Linux, le programme proposé par Scriibe est la version processeur : le champ n’a d’effet qu’avec un <i>llama-server</i> compilé pour une carte.{/if}</p>

      <h3>Quelle version des programmes ?</h3>
      <p>Les programmes que Scriibe installe lui-même sont <b>gérés</b> : chaque version de Scriibe fixe la version de <i>whisper-server</i> et de <i>llama-server</i> qu’elle a essayée, vérifiée par la signature de l’auteur. La page Installation montre cette version (« b8123 (vulkan), géré par Scriibe »). Un programme installé autrement (Homebrew, gestionnaire de paquets) est un <b>moteur du système</b> : Scriibe ne le prend que s’il n’a pas de moteur géré, sauf si tu coches « Utiliser d’abord les moteurs du système » dans Installation (réglage avancé, pour qui compile llama.cpp lui-même ; pris en compte au prochain lancement).</p>
      <p><b>Revenir à la version précédente d’un programme.</b> Scriibe garde la version qui servait avant la dernière installation d’un programme (celle de la mise à jour, d’un bouton ou du premier démarrage). Si la nouvelle te pose problème, la carte « État de l’installation » propose « Revenir à la version précédente » à côté du programme concerné. Avant de rien changer, Scriibe <i>essaie</i> la version précédente avec tes modèles, comme il l’a fait pour la nouvelle : si elle ne les lit plus (un modèle récent peut demander un programme récent), elle n’est pas rétablie, la page dit pourquoi et rien ne change. Si elle passe l’essai, elle sert dès la prochaine dictée, jamais au milieu d’une, et la version quittée devient la « précédente » : tu peux y retourner de la même façon. Ce retour ne concerne qu’un programme géré par Scriibe ; le retour de Scriibe lui-même (onglet Mise à jour) est un autre bouton.</p>
      <div class="links">
        {@render go('Choisir les moteurs', 'engines', 'moteurs')}
        {@render go('Installer un modèle', 'engines', 'install-modeles-recommandes')}
        {@render go('Comparer avec le banc de dictée', 'measures', 'bench-banc-de-dictee-les-17-phrases-de-scribe')}
      </div>
    </div>
    {/if}
    {#if show('privacy')}
    <div class="sec" data-help="privacy" hidden={hideSec('privacy')}>
      <h2>Sur cet ordinateur ou en ligne</h2>
      <p>{privacySummary}</p>
      <ul>
        <li><b>Whisper</b> (transcription) et <b>llama.cpp</b> (mise au propre) tournent sur cet ordinateur : ta voix et ton texte restent sur l’ordinateur.</li>
        <li><b>Deepgram</b> reçoit l’enregistrement de chaque dictée, une fois la touche relâchée (rien en dehors de tes dictées) ; <b>OpenRouter</b> reçoit le texte transcrit pour le mettre au propre.</li>
        <li><b>Mémoire</b> : Whisper s’arrête après 10 minutes sans dictée et revient à l’appui de la touche, pendant que tu parles ; le modèle de mise au propre de llama.cpp se libère après 30 minutes par défaut (réglable, pour l’un comme pour l’autre : de 1 minute à 1 heure, ou « Jamais »). <i>Pourquoi :</i> ils occupent plusieurs Go de mémoire. Après une libération, la première dictée est plus lente : sur un ordinateur sans carte graphique, compte 15 à 45 s pour le modèle local ; le préchargement au lancement l’évite pour la première.</li>
        <li>Les mots de « Mes mots » accompagnent la dictée : vers Deepgram et OpenRouter si tu les utilises.</li>
        <li>La traduction passe toujours par le moteur de mise au propre, même en Littéral.</li>
        <li>Choisis « Aucune » comme mise au propre pour ne charger aucun modèle : le texte est transcrit tel quel (signes dictés, dictionnaire, typographie). Les modes et la traduction sont alors indisponibles.</li>
        <li>L’historique, le dictionnaire, les réglages et les passages du banc restent sur cet ordinateur, dans le dossier de données (Données et système).</li>
        <li>Historique, carte « Confidentialité de l’historique » : décoche « Garder le texte des dictées » pour ne garder que les statistiques (date, appli, mots, durée, temps), ou « Ne garder que les derniers jours » : les dictées plus anciennes sont supprimées, il n’en reste que des totaux par jour, sans texte, pour l’Accueil. Un aperçu du nombre de dictées touchées s’affiche avant toute suppression. Cela ne change pas ce que reçoivent Deepgram ou OpenRouter pendant la dictée.</li>
        <li>Les clés de Deepgram et d’OpenRouter ne sont jamais affichées ni écrites dans le journal ; {#if mac}elles sont rangées dans le trousseau du Mac.{:else if linux}sous Linux, elles sont rangées dans le trousseau du bureau (Secret Service, paquet libsecret-tools) ; sans trousseau, rien n’est enregistré et tu les donnes par des variables d’environnement, avant de lancer Scriibe.{:else}elles sont rangées dans le Gestionnaire d’identifiants de Windows.{/if}</li>
      </ul>
      <div class="links">{@render go('Les moteurs', 'engines', 'moteurs')}{@render go('Confidentialité de l’historique', 'history', 'conservation')}</div>
    </div>
    {/if}
    {#if show('profile')}
    <div class="sec" data-help="profile" hidden={hideSec('profile')}>
      <h2>Profil</h2>
      <h3>Plusieurs utilisateurs</h3>
      <p>Si plusieurs personnes dictent sur le même ordinateur (ou si tu veux séparer deux usages), chacune a son <b>utilisateur</b> : son dictionnaire, ses modes personnels, ses commandes, son historique et ses statistiques, et ses réglages de personne (prénom, genre, langues, mode choisi, conservation de l’historique). Les touches, le micro, les sons, les moteurs, l’apparence et les clés d’API restent ceux de l’ordinateur, communs à tous. Tout est rangé dans le dossier de données, sous « utilisateurs ». Une personne seule n’a qu’un utilisateur (« Principal ») et ne voit presque rien de ce chapitre.</p>
      <ul>
        <li><b>Gérer les utilisateurs.</b> Profil, carte « Utilisateurs » : « Créer un utilisateur » (vide, ou copié de l’utilisateur actif : ses réglages de personne et son dictionnaire, jamais l’historique ni les statistiques), « Renommer », « Utiliser » pour passer à un autre, « Mettre de côté ».</li>
        <li><b>Passer de l’un à l’autre.</b> Par la carte « Utilisateurs » ou, dès qu’il y a deux utilisateurs, par le sous-menu « Utilisateur » de l’icône {trayNear}, qui coche l’utilisateur actif. Il n’y a pas de raccourci clavier, pour ne pas changer sans le voir. Le changement est refusé pendant une dictée. La page se recharge ; l’Accueil te salue par le nom de l’utilisateur actif (si ton prénom est vide) et montre ses statistiques. Le début de la consigne du modèle change (mots, mode, genre) : le modèle est préchargé de nouveau et la première dictée qui suit peut être un peu plus lente.</li>
        <li><b>Mettre de côté.</b> (Le bouton remplace « Supprimer » : rien n’est effacé.) Après confirmation, le dossier de l’utilisateur est déplacé dans « utilisateurs-supprimes », dans le dossier de données : Scriibe ne l’efface jamais. Pour le reprendre, remets son dossier dans « utilisateurs » à la main, puis relance Scriibe. L’utilisateur actif ne se met pas de côté : passe d’abord à un autre.</li>
        <li><b>Deux fenêtres, ou l’icône pendant que la page est ouverte.</b> Si l’utilisateur change pendant que la page est ouverte, elle s’en aperçoit en quelques secondes et se recharge. Si tu enregistres juste avant, Scriibe refuse d’écrire chez l’autre utilisateur, recharge la page et te le dit : rien n’est mélangé, mais ce que tu venais de faire est à refaire.</li>
      </ul>
      <p>La sauvegarde complète (Données et système) contient l’utilisateur actif et les réglages de l’ordinateur : pour sauvegarder tout le monde, fais-la pour chaque utilisateur, en passant de l’un à l’autre.</p>
      <div class="links">{@render go('Gérer les utilisateurs', 'profile', 'utilisateurs')}</div>

      <h3>Exporter et importer un utilisateur</h3>
      <p>Pour reprendre sa configuration sur un autre ordinateur, la sauvegarder ou la donner à quelqu’un : Profil, carte « Utilisateurs », « Exporter… » sur la ligne de l’utilisateur (l’actif ou un autre : on peut ainsi exporter avant de mettre un utilisateur de côté). Scriibe montre ce qui va partir, par catégorie, avec une case chacune et la liste en un clic, puis ouvre la boîte « Enregistrer sous » du système{#if linux} (sous Linux, où elle n’existe pas encore, le fichier est placé dans le dossier Documents). Un fichier qui existe déjà n’est jamais écrasé{/if}. Le fichier <b>.scriibe.json</b> n’est pas chiffré : relis-le avant de le partager.</p>
      <ul>
        <li><b>Ce qui part.</b> Les réglages de personne (langues, genre, mode choisi, fidélité de Simple, modes masqués du menu, puce des listes, commandes vocales et leurs phrases), les mots, les corrections, les modes personnels (avec ou sans leurs exemples), les consignes modifiées des modes livrés, les commandes perso et leurs phrases. Le <b>prénom et le nom affiché</b> sont décochés par défaut.</li>
        <li><b>Ce qui ne part jamais.</b> Les clés d’API, l’historique, les statistiques (et les réglages qui règlent leur conservation), le banc d’essai et les réglages de l’ordinateur (touches, micro, sons, moteurs, apparence). Pour tout sauvegarder, il y a la sauvegarde complète.</li>
        <li><b>Importer.</b> « Importer un utilisateur… », puis choisis le fichier (sous Linux, écris son chemin). Scriibe refuse ce qui n’est pas un fichier d’utilisateur ou qui est trop gros, puis montre un aperçu : un nom à donner et une case par catégorie. <b>Un import crée toujours un nouvel utilisateur</b>, qui ne devient pas actif d’office, et ne touche à aucun de ceux en place ; un nom déjà pris reçoit un numéro. Mêmes limites et mêmes règles que les imports du dictionnaire et des commandes : identifiants neufs, titres numérotés, raccourcis illisibles écartés. Relis un fichier venu de quelqu’un d’autre : une correction remplace un mot dans toutes tes dictées, une consigne est donnée au modèle, une commande appuie un raccourci de l’appli.</li>
      </ul>

      <h3>Les utilisateurs et les versions précédentes de Scriibe</h3>
      <p>Au premier lancement qui range les données par utilisateur, Scriibe fait d’abord une <b>sauvegarde</b> de tes fichiers dans « sauvegarde-avant-utilisateurs-<i>date</i> » (dans le dossier de données), puis crée l’utilisateur « Principal » avec ton prénom, ton dictionnaire, ton historique et tes statistiques. Scriibe n’efface jamais ce dossier : supprime-le toi-même quand tu es sûr de ne pas revenir en arrière. Il garde ton historique tel qu’il était, textes dictés compris, même si tu règles ensuite « Garder le texte » sur non ; la désinstallation l’envoie à la Corbeille avec le reste.</p>
      <ul>
        <li><b>Revenir à une version antérieure de Scriibe.</b> Elle ne connaît pas les utilisateurs : elle lit le dossier de données sans erreur, mais ton dictionnaire, tes modes et ton historique y paraîtront vides. Pour les retrouver, quitte Scriibe, puis remets à la main, à la racine du dossier de données, les fichiers du dossier de sauvegarde (settings.json, dictionary.json, history.json, history-totals.json). Si tu relances plus tard la nouvelle version, elle reprend l’utilisateur existant au lieu d’en refaire un.</li>
        <li><b>Copier le dossier de Scribe par-dessus.</b> Si tu copies le dossier de données de Scribe dans un dossier déjà rangé par utilisateur, Scriibe garde ton utilisateur tel quel et ne fusionne rien : les fichiers copiés sont mis de côté dans une nouvelle sauvegarde. Pour reprendre les données de Scribe, copie son dossier avant le premier lancement de cette version de Scriibe.</li>
        <li><b>Si le rangement échoue.</b> Scriibe garde l’ancien rangement pour ce lancement et réessaie au suivant ; le journal en dit la raison, et la carte « Utilisateurs » prévient que les utilisateurs ne sont pas disponibles.</li>
      </ul>
    </div>
    {/if}
    {#if show('indicator')}
    <div class="sec" data-help="indicator" hidden={hideSec('indicator')}>
      <h2>Apparence</h2>
      <p>Pendant la dictée, une petite pastille en bas de l’écran montre où en est Scriibe, sans que tu aies à regarder ailleurs. Elle ne prend jamais le focus : ce que tu tapes continue d’aller dans ton appli. <i>Pourquoi :</i> sans cela, tu ne saurais pas si Scriibe t’entend, avant d’avoir parlé dans le vide.</p>
      <div class="samples">
        {#each [['Écoute', 'listening'], ['Mise au propre', 'working'], ['Collé', 'done']] as [name, state] (state)}
          <div class="sample">
            <div class="stagebox"><OverlayView view={sample(state as View['state'])} levels={curve} inline /></div>
            <span class="muted">{name}</span>
          </div>
        {/each}
      </div>
      <ul>
        <li><b>Écoute</b> : « J’écoute… », ou un point ou une courbe qui suit ta voix selon le style. « Je n’entends rien… » ou « Je t’entends à peine… » si le micro est trop faible.</li>
        <li><b>Mise au propre</b> : un arc qui tourne (avec « Mise au propre… » dans la pastille), le temps de transcrire et de mettre au propre. Pour une traduction, la langue est annoncée.</li>
        <li><b>Collé</b> : un ✓ confirme que le texte est arrivé.</li>
        <li>{#if linux}Sous Linux, il n’y a pas encore d’icône : l’état se lit dans la barre latérale de la page.{:else}<b>{trayIcon}</b> change toujours de couleur : <b>gris</b> au repos, <b>rouge</b> pendant l’écoute, <b>orange</b> pendant le traitement, <b>vert</b> une fois le texte collé, <b>bleu</b> pour un message. Elle sert quand la pastille est coupée.{/if}</li>
        <li><b>Erreur</b> : quand une commande n’est pas reconnue ou ne se fait pas, ou quand la dictée échoue (micro, transcription), la pastille reste affichée avec ce qui s’est passé, jusqu’à un clic sur sa croix ✕ ou jusqu’à ta dictée suivante. Pour une commande, un court son grave l’accompagne (sauf si tu as coupé les sons). Cliquer la croix est conçu pour ne pas prendre le focus (ton appli le garde) ; si, sur ton système, la frappe ne va plus dans ton appli après un clic, reclique dans ton appli.</li>
        <li><b>Commande et traduction</b> : pendant une dictée de commande, la pastille prend une couleur à elle (rose par défaut) et montre un repère « ›_ » ; pendant une traduction, elle devient orange par défaut avec « A→ ». Ainsi tu vois du premier coup d’œil quel mode tu as lancé, sans dépendre de la seule couleur. Les deux couleurs se choisissent dans Apparence (« Couleur en commande », « Couleur en traduction »). Le style « point », trop petit pour un repère, change seulement de couleur. La commande l’emporte sur la traduction, comme à la dictée.</li>
        <li>Trois styles (pastille, point sobre, vumètre), trois positions, douze couleurs et une transparence réglable. La pastille est active par défaut ; elle se coupe dans les réglages. L’apparence de la fenêtre (claire, sombre ou celle du système) se règle au même endroit, dans Apparence.</li>
      </ul>
      <div class="links">{@render go('Régler l’indicateur', 'appearance', 'indicateur')}</div>
    </div>
    {/if}
    {#if show('data')}
    <div class="sec" data-help="data" hidden={hideSec('data')}>
      <h2>Données et système</h2>
      <h3>Lancer Scriibe à l’ouverture de session</h3>
      <p>Données et système, carte « Lancer au démarrage » : coche la case et Scriibe se lance tout seul quand tu ouvres ta session, <b>sans fenêtre</b> : l’icône {trayNear} est là et la touche de dictée est prête. C’est décoché par défaut ; décocher retire l’entrée. {#if mac}L’entrée est visible dans Réglages Système → Général → Ouverture (macOS peut afficher une notification « élément d’arrière-plan ajouté », c’est normal). Si tu déplaces Scriibe.app, lance-la une fois à la main : l’entrée se met à jour. Si tu l’as désactivée dans les Réglages Système, la case est décochée ; la recocher la réactive.{:else if linux}L’entrée est un fichier dans ~/.config/autostart, visible dans « Applications au démarrage » de ton environnement de bureau. Si tu déplaces Scriibe, lance-la une fois à la main : l’entrée se met à jour.{:else}L’entrée est visible dans le Gestionnaire des tâches, onglet « Applications de démarrage » ; si tu l’y désactives, la case est décochée, et la recocher la réactive. Si tu déplaces scriibe.exe, lance-le une fois à la main : l’entrée se met à jour. Au démarrage, aucune fenêtre noire ne s’ouvre.{/if}</p>

      <h3>Sauvegarder et restaurer tes données</h3>
      <p>Données et système, carte « Sauvegarder et transférer », en haut (sauvegarde complète) : « Enregistrer une sauvegarde » écrit un seul fichier (.scriibe.json) avec tes réglages et tes modes, ton dictionnaire, ton historique et tes statistiques. Scriibe le relit avant de dire « fait ». Le fichier est en clair et l’historique contient tes textes dictés : range-le où tu veux, pas dans le dossier de Scriibe. Les clés d’API, les modèles téléchargés, les bancs d’essai et les journaux n’en font pas partie. « Restaurer une sauvegarde » montre d’abord ce qui sera remplacé, demande ton accord, garde une copie de l’état actuel dans le dossier de données (avant-import-…) puis redémarre Scriibe. Si la sauvegarde vient d’un autre système, les touches, le micro, les sons et les chemins de modèles de cet ordinateur sont gardés. Plus bas, la même carte a une ligne par export et import d’une partie (utilisateur, dictionnaire, modes, commandes vocales) : chaque bouton ouvre, sur sa page, la carte d’export ou d’import que tu y trouves aussi ; la conservation de l’historique y est un lien vers sa carte.</p>

      <h3>Désinstaller Scriibe</h3>
      <p>Données et système, carte « Désinstaller Scriibe » (ou, en dépannage, la commande « scriibe desinstaller », qui montre la liste exacte avec « --liste » sans rien toucher). Scriibe montre d’abord <b>la liste exacte</b> de ce qui part, avec les tailles, et de ce qui reste ; propose une <b>sauvegarde</b> (cochée) ; puis demande une dernière confirmation. Si la sauvegarde échoue ou est annulée, rien n’est supprimé. Tout part <b>à la Corbeille</b> ({mac ? 'celle du Mac' : linux ? 'celle de ton bureau' : 'celle de Windows'}), donc récupérable tant que tu ne la vides pas : tes réglages, ton dictionnaire, ton historique, les moteurs téléchargés, les caches de la fenêtre et le programme lui-même. La case « Garder mes modèles téléchargés » laisse le dossier des modèles en place pour une réinstallation. Les modèles rangés ailleurs (LM Studio, par exemple) ne sont jamais touchés ; un lien vers un modèle est retiré sans toucher au modèle. Les clés d’API sont effacées {mac ? 'du trousseau (macOS peut redemander l’accès, jusqu’à une fois par clé ; sinon : Trousseaux d’accès, recherche « Scriibe »)' : linux ? 'du trousseau du bureau (« secret-tool clear service Scriibe account openrouter » si besoin) ; retire aussi DEEPGRAM_API_KEY et OPENROUTER_API_KEY de ton profil de shell si tu les y avais mises' : 'du Gestionnaire d’identifiants (Informations d’identification Windows, « Scriibe »)'}, et l’entrée de démarrage est retirée. {#if mac}Les autorisations de Scriibe sont retirées aussi (si besoin : Réglages Système → Confidentialité et sécurité) : après une réinstallation, macOS les redemande, Surveillance de l’entrée (la touche), Accessibilité (le collage) et Micro, et Scriibe doit être relancée après chacune. Si tu retires Scriibe d’une de ces listes avec le « − », le « + » la retrouve avec ⌘ + Maj + G, en tapant ~/Applications. {/if}Pour finir, Scriibe se ferme, un assistant fait le travail et un dernier message dit ce qui est parti et ce qui reste. Le bouton est grisé si la variable SCRIIBE_DATA est définie (essais), et un programme compilé ou partagé n’est pas supprimé.</p>
    </div>
    {/if}
    {#if show('measures')}
    <div class="sec" data-help="measures" hidden={hideSec('measures')}>
      <h2>Mesures et essais</h2>
      <p>Ces outils ne servent pas au quotidien : ils répondent à une question précise. Choisis-les selon ce que tu veux savoir.</p>
      {@render question('Scriibe marche-t-il bien chez moi, en vrai ?', 'Le Banc d’essai (Mesures et essais) : tu lis 17 phrases pièges (hésitations, reprises, questions, signes dictés), et chacune est contrôlée automatiquement. Il montre ce que Whisper a entendu, ce qui serait collé, les temps de chaque étape, et le niveau du micro.')}
      {@render question('Les phrases du banc ne sont pas dans la bonne langue.', 'Elles suivent la langue dictée (Dicter → « Langue dictée »), pas la langue de l’interface : Whisper transcrit dans la langue choisie, donc on lit des phrases de cette langue. Pour lire les 17 phrases en anglais, choisis « Anglais », puis remets « Français » quand tu as fini. Le test de frappe, lui, suit la langue de l’interface.')}
      {@render question('Qu’est-ce qu’un changement a modifié ?', 'Chaque passage du banc est gardé avec ses réglages (version, moteurs, modèles, micro). Refais un passage après avoir changé un réglage ou installé une mise à jour, puis « Comparer deux passages » : les mots changés, et les contrôles gagnés ou perdus. C’est ainsi qu’on juge Whisper « small » contre « base », ou le cloud contre le local.')}
      {@render question('Quel moteur choisir sur mon ordinateur ?', 'L’assistant de l’Accueil propose une chaîne selon les cœurs, la mémoire et la carte graphique, avec les temps mesurés sur un portable ordinaire. Un passage du banc dit ensuite si elle te convient. Attention : un seul passage de 17 phrases donne une tendance, pas une mesure ferme ; relire les phrases change aussi ce que Whisper entend.')}
      {@render question('Comment retrouver les dictées que le modèle a retouchées ?', 'Dans l’Historique, coche « Dictées reformulées » : seules restent les dictées dont la mise au propre a changé le texte (la pastille « Reformulée » les marque aussi), quel que soit le mode, Simple compris. Le filtre se combine avec la période, l’appli et les mots cherchés. Ne comptent pas : une dictée que le garde-fou a écartée (ton texte brut a été collé), une dictée sautée ou trop courte pour le modèle, ou dont le texte n’a pas bougé. Si le texte des dictées n’est pas gardé, on ne peut pas comparer : la dictée compte dès que le modèle a répondu.')}
      {@render question('Combien de temps j’attends ?', 'L’Historique donne, pour chaque dictée, le temps de transcription, de mise au propre et le total depuis le relâchement de la touche. Le Journal garde une ligne par étape (jamais le texte).')}
      {@render question('Quel modèle a servi à mettre ma dictée au propre ?', 'L’Historique l’indique sous chaque dictée où le modèle a travaillé : « Modèle utilisé : … » (mise au propre, traduction, ou réponse écartée par le garde-fou, et aussi un échec du modèle). Rien n’est écrit pour une dictée courte, sautée ou sans mise au propre, puisque aucun modèle n’a été appelé. Les dictées faites avant cette fonction n’ont pas cette information.')}
      {@render question('Combien de temps ai-je gagné chaque jour ?', 'Le titre de chaque carte de l’Historique donne, à la suite du nombre de dictées et de mots, le temps gagné ce jour-là (par exemple « 12 dictées · 340 mots · 14 min gagnés »). Le calcul est celui de l’Accueil, dictée par dictée, à ta vitesse au clavier.')}
      {@render question('Comment est calculé le temps gagné de l’Accueil ?', `Pour chaque dictée, Scriibe compare le temps passé à parler au temps qu’il t’aurait fallu pour taper le même texte, à ta vitesse au clavier (réglée à ${v?.typingWPM ?? 40} mots par minute dans « Ma vitesse au clavier », pour tout l’historique, jours purgés compris : il n’en reste que les totaux du jour).`)}
      {@render question('Quelle est ma vraie vitesse de frappe ?', 'Dans Mesures et essais, « Ma vitesse au clavier » : tu recopies un texte de quelques lignes, le chrono part à ta première lettre, les fautes passent en rouge, et l’essai s’arrête quand le texte est identique (ou avec « Terminer »). Le résultat est net (mots du texte × part de lettres justes ÷ minutes). Ne sont pas retenus : un essai sous 90 % de lettres justes, plus court que 12 s, plus long que 10 min ou au-delà de 200 mots/min. « Utiliser » reporte la moyenne des essais retenus dans ta vitesse au clavier ; le temps gagné est alors recalculé pour tout l’historique.')}
      {@render question('Le rapport, à quoi sert-il ?', 'Mesures et essais → « Rapport à me coller » → « Copier le rapport » met dans le presse-papiers l’état de l’installation, le dernier passage du banc et les dernières lignes du journal : c’est ce qu’il faut coller pour qu’on t’aide à comprendre un problème.')}
      <div class="links">{@render go('Mesures et essais', 'measures', 'bench-banc-de-dictee-les-17-phrases-de-scribe')}{@render go('Rapport et journal', 'measures', 'journal-rapport-a-me-coller')}</div>
    </div>
    {/if}
    {#if show('problems')}
    <div class="sec" data-help="problems" hidden={hideSec('problems')}>
      <h2>Problèmes fréquents</h2>
      {@render question('Scriibe n’entend rien.', `Le niveau du micro se voit dans le banc d’essai (Mesures et essais). ${mac ? 'Sur Mac, vérifie « Microphone » dans Réglages Système → Confidentialité et sécurité : l’interrupteur de Scriibe doit être activé ; quitte ensuite Scriibe et relance-le.' : linux ? 'Vérifie le volume d’entrée dans les réglages son du système.' : 'Sous Windows, vérifie Paramètres → Confidentialité → Microphone : l’accès au micro doit être autorisé.'} Vérifie aussi le micro choisi (Dicter → Micro).`)}
      {@render question('Rien ne se colle, ou une phrase manque.', `Regarde le journal (Mesures et essais, en bas de la page) : chaque dictée y laisse une ligne « collage: … signes envoyés à … ». Si la ligne dit « copié seulement », le texte est dans le presse-papiers : ${pasteKey} le colle. ${pasteNote} Si la ligne dit que le texte a été envoyé mais que rien n’apparaît, l’appli n’a pas lu le presse-papiers : essaie dans ${editor} pour voir si le problème vient de l’appli, et copie le rapport.`)}
      {@render question('Ma touche ne fait rien.', `Dicter → « Tester ma touche », puis maintiens la touche : si Scriibe ne passe pas en écoute, un autre programme la capte peut-être (outil de macros, logiciel du clavier). Choisis une autre touche ou une combinaison. ${mac ? 'Sur Mac, vérifie surtout que Scriibe a l’autorisation « Surveillance de l’entrée » (Réglages Système → Confidentialité et sécurité), puis quitte Scriibe et relance-le : sans elle, le journal dit que macOS refuse la touche globale.' : linux ? '' : 'Si le journal parle d’un crochet clavier refusé, relance Scriibe.'}`)}
      {@render question('La pastille reste bloquée en attente alors que j’ai relâché la touche.', 'Le plus souvent, il suffit d’appuyer de nouveau sur la touche de dictée, puis de la relâcher : la pastille se débloque. Si elle reste bloquée malgré cela, ouvre le journal (Mesures et essais, en bas de la page) pour voir la dernière étape notée, ou quitte Scriibe et relance-le.')}
      {@render question('Le début de ma phrase est perdu.', `Avec un casque Bluetooth, le système bascule en mode « mains libres » à l’ouverture du micro (1 à 3 s) : attends que la pastille affiche « J’écoute… » avant de parler, ou mieux, choisis un micro filaire ou USB dans Dicter → Micro. Un micro de portable est souvent faible : le Banc d’essai montre son niveau.`)}
      {@render question('La première phrase après une longue pause est lente.', 'Pour rendre de la mémoire, Whisper s’arrête après 10 minutes sans dictée et le modèle de mise au propre de llama.cpp après la durée réglée (« Garder le modèle chargé »). Ils reviennent à l’appui de la touche : Whisper en une seconde environ, le modèle local en 15 à 45 s sans carte graphique. Choisis « tant que Scriibe tourne » pour le garder chargé.')}
      {@render question('Il manque un programme ou un modèle.', `Moteurs et modèles (cartes d’installation) : whisper-server, un modèle Whisper (ggml-base.bin pour commencer), et pour une mise au propre locale llama-server et un modèle GGUF. Chaque téléchargement montre sa taille et sa source avant de demander ton accord ; une connexion coupée reprend là où elle s’était arrêtée.${mac ? ' Sur Mac, la mise à jour de Scriibe les installe ; pour les avoir sans attendre, passe par Homebrew : « brew install whisper-cpp » et « brew install llama.cpp ».' : ''}`)}
      {@render question('Avec llama.cpp, la mise au propre ne démarre pas.', 'Il faut llama-server et un fichier modèle .gguf (Moteurs et modèles, cartes d’installation, qui disent ce qui manque). Si le journal du moteur parle de mémoire, essaie « Processeur seulement » dans Moteurs et modèles → Carte graphique : sur une carte de 2 Go, le modèle ne tient pas toujours.')}
      {@render question('Ma question a reçu une réponse au lieu d’être écrite.', 'Le garde-fou écarte la plupart de ces sorties : un mode qui reformule réessaie en Simple, sinon le texte est collé sans mise au propre. S’il en laisse passer une avec un mode personnel, ajoute à ce mode un exemple de question.')}
      {@render question('Whisper écrit « Mardi » ou « Vendredi » avec une majuscule.', 'En français les jours s’écrivent sans majuscule, mais Whisper les écrit parfois à l’anglaise. Ce n’est qu’une question de présentation : le sens ne change pas. Quand un modèle de mise au propre est actif, il corrige ce défaut ; sans lui (mode Littéral, mise au propre « Aucune »), la majuscule reste. Pour l’éviter, ajoute dans le Dictionnaire une correction automatique « mardi » → « mardi » (une par jour) : elle remplace toute écriture par la tienne, majuscule comprise. Attention, elle met aussi le jour en minuscule en début de phrase.')}
      {@render question('Un mot est toujours mal écrit.', 'Ajoute-le dans « Mes mots », ou une correction automatique (ce que Whisper entend → ce qu’il doit écrire). Un modèle Whisper plus gros entend mieux mais prend plus de temps : le Banc d’essai permet de le mesurer sur tes phrases.')}
      {@render question('La musique ou la vidéo ne s’arrête pas.', `Vérifie que « Mettre en pause la musique ou la vidéo » est cochée (Dicter). Le journal dit ce que Scriibe voit : « rien ne joue » liste les applis audio et leur niveau, « pause demandée » dit à qui la commande est partie. Pendant un appel, rien n’est mis en pause, exprès.`)}
      {@render question('La fenêtre est vide ou ne s’ouvre pas.', mac ? 'Clique sur l’icône dans la barre des menus → « Ouvrir Scriibe ». Fermer la fenêtre ne quitte pas Scriibe : pour l’arrêter, « Quitter Scriibe ».' : linux ? 'Cherche « Scriibe » dans la liste des applications, ou clique sur son icône en haut à droite → « Ouvrir Scriibe ». Fermer la fenêtre ne quitte pas Scriibe : pour l’arrêter, « Quitter Scriibe ».' : 'Clic droit sur l’icône près de l’horloge → « Ouvrir Scriibe ». Si WebView2 manque, la même interface s’ouvre dans ton navigateur. Fermer la fenêtre ne quitte pas Scriibe : pour l’arrêter, « Quitter Scriibe ».')}
      {@render question('Comment mettre à jour ?', `Données et système : « Chercher une nouvelle version » dit si une version plus récente que la tienne est publiée (version, date, source) ; aucun compte ni jeton n’est nécessaire. ${mac ? '« Installer et redémarrer » demande confirmation, télécharge la nouvelle version, remplace l’application Scriibe.app et la relance, en gardant l’ancienne à côté.' : linux ? '« Installer et redémarrer » demande confirmation, télécharge la nouvelle version, remplace le programme scriibe et relance Scriibe, en gardant l’ancien à côté (scriibe.old).' : '« Installer et redémarrer » demande confirmation, télécharge la nouvelle version, remplace scriibe.exe et relance Scriibe, en gardant l’ancien à côté (scriibe.exe.old).'} La recherche automatique (toutes les 6 heures) est décochée au départ. Cette page explique aussi ce qui part sur Internet, c’est-à-dire rien de personnel.`)}
      {@render question('Comment choisir une autre version, ou en remettre une d’avant la 0.14.0 ?', `Dans Données et système → Mise à jour, « Choisir une version » liste les versions publiées que Scriibe peut vérifier (signées par l’auteur, depuis la 0.14.0) : plus récentes, la même ou plus anciennes. Pour une plus ancienne, Scriibe demande ce que tu veux faire de tes réglages : garder les actuels, ou reprendre ceux que tu avais en quittant cette version (proposé d’office quand cette version ne sait pas lire tes réglages actuels). Tes réglages actuels sont sauvegardés avant ; l’historique, le dictionnaire et les utilisateurs ne sont jamais touchés ; la version quittée n’est plus proposée toute seule. Une version d’avant la 0.14.0 n’a pas de signature : Scriibe ne l’installe pas. Pour en remettre une quand même : sauvegarde tes données, télécharge le fichier de ton système sur https://github.com/scarou/Scriibe/releases (${mac ? 'Scriibe-…-macos.zip' : linux ? 'scriibe-linux-x64.zip' : 'scriibe-windows-x64.zip'}), ferme Scriibe, ${mac ? 'remplace Scriibe.app du dossier Applications par celle du zip' : linux ? 'remplace scriibe par celui du zip (chmod +x scriibe), en gardant l’ancien à côté' : 'remplace scriibe.exe par celui du zip, en gardant l’ancien à côté'}, puis relance Scriibe. Ces anciennes versions n’ont ni « Revenir », ni la surveillance du démarrage, ni la vérification des fichiers, et affichent sans pouvoir les changer les réglages récents.`)}
      {@render question('Comment revenir à la version précédente, ou réparer à la main ?', `Après une mise à jour, l’ancienne version est gardée à côté de la nouvelle. Dans Données et système → Mise à jour, « Revenir à la version précédente » la remet en place (rien n’est téléchargé) et redémarre Scriibe. Si Scriibe ne démarre plus, ferme-le puis tape dans un terminal ${mac ? '/Applications/Scriibe.app/Contents/MacOS/Scriibe revenir (Scriibe.app doit être dans Applications ; ailleurs, remplace le début par son chemin ; la relance se fait par « open », comme un double-clic)' : linux ? '~/scriibe/scriibe revenir (ou le chemin où tu as mis scriibe)' : 'C:\\scriibe\\scriibe.exe revenir (ou le chemin du dossier où tu as mis scriibe.exe ; scriibe n’est pas dans le PATH)'}. Si le programme a disparu (coupure de courant pendant une mise à jour) mais que l’ancien est encore à côté : ${mac ? 'dans Applications, renomme Scriibe.app.old en Scriibe.app (retire « .old »), puis ouvre Scriibe. Scriibe.app.old est l’ancienne application, gardée telle quelle ; son nom finit par .old, donc macOS ne la prend pas pour une application et n’en fait pas une seconde Scriibe. Ne la lance pas et ne la supprime pas.' : linux ? 'dans le dossier de Scriibe, mv scriibe.old scriibe, chmod +x scriibe, puis lance-le.' : 'dans le dossier de Scriibe, renomme scriibe.exe.old en scriibe.exe, puis lance-le.'}`)}
      <div class="links">{@render go('Installation', 'engines', 'install-etat-de-linstallation')}{@render go('Rapport et journal', 'measures', 'journal-rapport-a-me-coller')}{@render go('Mise à jour', 'data', 'update-version')}</div>
    </div>
    {/if}
    {#if show('about')}
    <div class="sec" data-help="about" hidden={hideSec('about')}>
      <HelpAbout />
    </div>
    {/if}
  </section>
</div>

<style>
  /* Sommaire fixe, seule la carte de texte défile ; jamais de retour à la ligne (sinon le sommaire passerait au-dessus et le sticky recouvrirait le texte). */
  .layout { display: flex; gap: 14px; align-items: flex-start; flex-wrap: nowrap; }
  .toc { list-style: none; margin: 0; padding: 0; width: clamp(140px, 24%, 220px); flex: none; display: flex; flex-direction: column; gap: 2px; position: sticky; top: calc(var(--page-head, 0px) + var(--help-search, 0px) + 8px); max-height: calc(100vh - var(--page-head, 0px) - var(--help-search, 0px) - 24px); overflow-y: auto; }
  .toc button { width: 100%; text-align: left; border: 0; background: transparent; padding: 8px 10px; border-radius: 8px; }
  .toc button:hover { background: var(--line); }
  .toc button.active { background: var(--accent); color: var(--accent-ink); }
  .body { flex: 1 1 0; min-width: 0; margin: 0; max-width: 1100px; }
  /* Fenêtre étroite : la barre principale (210 px) et le sommaire laisseraient moins de 300 px au texte ; le sommaire devient une bande fixe en haut. */
  @media (max-width: 860px) {
    .layout { flex-direction: column; align-items: stretch; gap: 8px; }
    .toc { flex-direction: row; width: auto; max-height: none; overflow-x: auto; overflow-y: hidden; top: calc(var(--page-head, 0px) + var(--help-search, 0px)); z-index: 5; padding: 6px 0; background: var(--bg); }
    .toc li { flex: none; }
    .toc button { width: auto; white-space: nowrap; }
    .body { flex: none; }
  }
  .body h3 { margin: 18px 0 6px; font-size: 1rem; }
  .body p, .body li { line-height: 1.5; }
  .body ul, .body ol { padding-left: 1.3rem; display: flex; flex-direction: column; gap: 8px; }
  .example { margin: 10px 0; padding: 10px 12px; border-radius: 10px; background: var(--bg); }
  .example .line { display: flex; gap: 10px; align-items: baseline; white-space: pre-line; }
  .example .who { flex: none; width: 96px; font-size: 0.78rem; font-weight: 600; color: var(--muted); }
  .example .who.strong { color: var(--accent); }
  .example .note { margin: 4px 0 0 106px; font-size: 0.85rem; color: var(--muted); }
  .tip { margin: 12px 0; padding: 10px 12px; border-radius: 10px; background: color-mix(in srgb, var(--accent) 12%, transparent); }
  .q { margin: 12px 0; }
  .q > div { margin-top: 2px; line-height: 1.5; }
  .links { display: flex; gap: 8px; flex-wrap: wrap; margin-top: 14px; }
  .go { font-size: 0.9rem; }
  .samples { display: flex; gap: 10px; flex-wrap: wrap; margin: 10px 0; }
  .sample { display: flex; flex-direction: column; align-items: center; gap: 4px; }
  .stagebox { min-width: 150px; min-height: 64px; display: flex; align-items: center; justify-content: center; border-radius: 10px; background: var(--stage); }
</style>
