<script lang="ts">
  import Card from '../components/Card.svelte';
  import { confirmBox, notice } from '../lib/dialog.svelte';
  import { onMount } from 'svelte';
  import { api, openLink } from '../lib/api';
  import { percent } from '../lib/format';
  import { mo } from '../lib/display.svelte';
  import { t } from '../lib/i18n.svelte';
  import { settings } from '../lib/settings.svelte';
  import { mayGoOnline } from '../lib/offline';

  interface UpdateState {
    windows: boolean;
    mac: boolean;
    /** Vrai sous Windows et sur Mac : Scriibe sait installer la nouvelle version. */
    installs: boolean;
    current: string;
    commit: string | null;
    repo: string;
    progress: { state: 'idle' | 'running' | 'installed' | 'reverting' | 'failed'; done?: number; total?: number; error?: string };
    /** Une mise à jour qui n'a pas abouti (retour automatique, retour impossible, interrompue), tant qu'elle n'est pas lue. */
    /** La version gardée de côté par la dernière mise à jour, si on peut y revenir ; sinon rien. */
    previous: string | null;
    /** Le chemin réel du programme, pour la commande « revenir » tapée dans un terminal. */
    program: string | null;
    notice: { kind: 'returned' | 'already-returned' | 'return-failed' | 'interrupted'; from: string; to: string } | null;
  }
  interface Found {
    ok: boolean;
    error?: string;
    up_to_date: boolean;
    /** Faux sur un système sans installation intégrée, ou si la Release n'a pas de fichier pour ce système : Scriibe signale la version mais ne l'installe pas. */
    installable: boolean;
    version: string;
    title: string;
    date: string;
    size: number;
    source: string;
    /** Release sans manifeste signé valide : signalée, jamais installée (la raison, venue du serveur). */
    unverifiable: string | null;
    /** Manifeste d'un format plus récent : cette version se met à jour à la main. */
    manual: boolean;
    release_url: string;
    /** Réponse de « Réinstaller » (et non de la recherche d'une nouvelle version). */
    reinstall?: boolean;
    /** Mac : la nouvelle version est signée par un autre certificat (macOS redemandera les autorisations). */
    signer_changed: boolean;
    /** Cette version n’a pas démarré chez toi : Scriibe ne la propose plus d’elle-même, « réessayer » à la main. */
    refused?: boolean;
    /** Version plus ancienne que l’installée, choisie dans la liste : « Revenir à ». */
    goBack?: boolean;
    /** Pour un retour : le choix des réglages (garder les actuels, ou reprendre ceux de l’instantané pris en quittant cette version). */
    settings?: {
      default: 'keep' | 'snapshot';
      /** Faux : la version visée ne sait pas lire les réglages actuels (lecture seule). */
      targetReadsCurrent: boolean;
      snapshot: { name: string; date: string; from: string; to: string } | null;
    } | null;
  }
  interface VersionEntry {
    version: string;
    title: string;
    date: string;
    size: number;
    action: 'update' | 'reinstall' | 'go-back';
    releaseUrl: string;
  }

  let u = $state<UpdateState | null>(null);
  let found = $state<Found | null>(null);
  /** « Hors ligne strict » : les boutons qui vont sur GitHub portent la mention « en ligne » (D2). */
  let strictOffline = $derived(!mayGoOnline(!!settings.value?.strictOffline));
  let searching = $state(false);
  /** La liste des versions qu’on peut choisir (vérifiées), une fois demandée. */
  let versions = $state<VersionEntry[] | null>(null);
  /** Pour un retour : les réglages gardés ou repris. */
  let settingsChoice = $state<'keep' | 'snapshot'>('keep');

  /** La liste des versions : celles que le réseau n'a pas laissé lire (le serveur les signale au lieu de les taire). */
  let unreadable = $state<string[]>([]);
  /** Un message du programme (erreur, refus), traduit s'il est dans le pack de la langue (lot 2, M5). */
  const server = (message?: string | null) => (message ? t(message) : '');

  /** « 20261101-233000 » (heure UTC, nom de l'instantané) → « 02/11/2026 » à Paris : le jour de l'heure locale (lot 2, M10). */
  const snapshotDay = (d: string) => {
    const at = new Date(Date.UTC(+d.slice(0, 4), +d.slice(4, 6) - 1, +d.slice(6, 8), +d.slice(9, 11) || 0, +d.slice(11, 13) || 0));
    if (Number.isNaN(at.getTime())) return `${d.slice(6, 8)}/${d.slice(4, 6)}/${d.slice(0, 4)}`;
    const two = (n: number) => String(n).padStart(2, '0');
    return `${two(at.getDate())}/${two(at.getMonth() + 1)}/${at.getFullYear()}`;
  };

  /** « Choisir une version » : les Releases signées et vérifiables pour ce système (depuis la 0.14.0). */
  async function listVersions() {
    searching = true;
    const r = await api<{ ok: boolean; error?: string; versions: VersionEntry[]; unreadable?: string[] }>('update/versions', {});
    searching = false;
    if (!r.ok) return void (await notice(server(r.error)));
    versions = r.versions;
    unreadable = r.unreadable ?? [];
  }

  /** Une version choisie dans la liste : relue et revérifiée ; la page montre ce qui va se passer avant toute installation. */
  async function choose(v: VersionEntry) {
    searching = true;
    const r = await api<Found>('update/version-check', { version: v.version });
    searching = false;
    if (!r.ok) return void (await notice(server(r.error)));
    if (r.manual) return void (await notice(t('Cette version se met à jour à la main : télécharge-la depuis sa page sur GitHub.') + '\n' + r.release_url));
    if (r.unverifiable || !r.installable) {
      return void (await notice(t('Version publiée, pas encore vérifiable : Scriibe ne l’installe pas. Réessaie plus tard.') + (r.unverifiable ? '\n' + server(r.unverifiable) : '')));
    }
    found = r;
    settingsChoice = r.settings?.default ?? 'keep';
  }

  async function load() {
    u = await api<UpdateState>('update');
  }

  async function check() {
    searching = true;
    found = await api<Found>('update/check', {});
    searching = false;
  }

  /** « Réinstaller cette version » : la Release de la version installée, vérifiée par son manifeste ; refusée s'il manque. */
  async function reinstall() {
    if (!u) return;
    searching = true;
    const r = await api<Found>('update/reinstall-check', {});
    searching = false;
    if (!r.ok) return void (await notice(server(r.error)));
    if (r.manual) return void (await notice(t('Cette version se met à jour à la main : télécharge-la depuis sa page sur GitHub.') + '\n' + r.release_url));
    if (r.unverifiable || !r.installable) {
      return void (await notice(t('Version publiée, pas encore vérifiable : Scriibe ne l’installe pas. Réessaie plus tard.') + (r.unverifiable ? '\n' + server(r.unverifiable) : '')));
    }
    found = r;
    await install(t('Réinstaller la version {version} ({size})', { version: r.version, size: mo(r.size) }), t('Réinstaller et redémarrer'));
  }

  async function noticeSeen() {
    await api('update/notice-seen', {});
    await load();
  }

  /** « Revenir à la version précédente » : remet la version gardée de côté, sans réseau, puis redémarre. */
  async function revert() {
    if (!u?.previous) return;
    if (!(await confirmBox(
        [
          t('Revenir à la version {version} ?', { version: u.previous }),
          t('Scriibe remet la version précédente, gardée par la dernière mise à jour, et redémarre. Rien n’est téléchargé. Si les réglages ont changé de format, ceux d’avant la mise à jour sont rétablis. La version {current} ne te sera plus proposée toute seule.', { current: u.current }),
        ].join('\n'),
        { confirm: t('Revenir et redémarrer') },
      ))) return;
    const out = await api('update/revert', { confirmed: true });
    if (!out.ok) await notice(server(out.error));
    else await notice(t('✔ Retour fait. Scriibe redémarre : une nouvelle fenêtre s’ouvre dans quelques secondes (celle-ci peut être fermée).'));
    await load();
  }

  async function install(question?: string, confirm?: string) {
    if (!found) return;
    if (!(await confirmBox(
        [
          question ?? (found.goBack
            ? t('Revenir à la version {version} ({size})', { version: found.version, size: mo(found.size) })
            : t('Installer la version {version} ({size})', { version: found.version, size: mo(found.size) })),
          t('depuis {source} ?', { source: found.source }),
          '',
          ...(found.signer_changed ? [t('Attention : cette version est signée par un autre certificat que la tienne. macOS te redemandera les autorisations (Microphone, Surveillance de l’entrée…) au redémarrage.'), ''] : []),
          t('Scriibe va redémarrer.'),
        ].join('\n'),
        { confirm: confirm ?? (found.goBack ? t('Revenir et redémarrer') : t('Installer et redémarrer')) },
      ))) return;
    // La version montrée et confirmée : le serveur refuse d'en installer une autre (une autre fenêtre a pu en chercher une entre-temps).
    const asked = { confirmed: true, version: found.version };
    const out = await api('update/install', found.goBack ? { ...asked, settings: settingsChoice } : asked);
    if (!out.ok) await notice(server(out.error));
    found = null;
    await load();
  }

  onMount(() => {
    void load();
    void settings.load();
    const timer = setInterval(() => void load(), 1500);
    return () => clearInterval(timer);
  });
</script>

{#if u}
  <Card help="problems" id="update-version" title={t('Version de Scriibe')}>
    <div class="muted">
      {t('Version installée : {version}', { version: u.current })}{u.installs ? '' : t(' — sur ce système, Scriibe signale une nouvelle version mais ne l’installe pas encore')}
    </div>

    {#if u.notice}
      <div class="warn">
        {#if u.notice.kind === 'returned'}
          {t('La version {to} n’a pas démarré chez toi : Scriibe est revenu à la version {from}. Elle ne sera plus proposée toute seule ; tu pourras la réessayer à la main.', { to: u.notice.to, from: u.notice.from })}
        {:else if u.notice.kind === 'already-returned'}
          {t('La version {to} n’a de nouveau pas démarré. Pour revenir à la version {from}, utilise « Revenir à la version précédente ».', { to: u.notice.to, from: u.notice.from })}
        {:else if u.notice.kind === 'return-failed'}
          {t('Le retour à la version {from} n’a pas pu se faire. Le détail est dans le Journal.', { from: u.notice.from })}
        {:else}
          {t('La mise à jour vers la version {to} a été interrompue : la version {from} continue. Tu peux la relancer.', { to: u.notice.to, from: u.notice.from })}
        {/if}
        <button onclick={noticeSeen}>{t('J’ai lu')}</button>
      </div>
    {/if}
    {#if strictOffline}<p class="muted">{t('Hors ligne strict : chercher ou installer une mise à jour de Scriibe va sur Internet. Décoche « Hors ligne strict » ({page:engines}) le temps de la mise à jour, puis recoche-la.')}</p>{/if}
    <div class="row">
      <button onclick={check} disabled={searching || strictOffline}>{t('Chercher une nouvelle version')}</button>
      {#if u.installs}<button onclick={reinstall} disabled={searching || strictOffline} title={t('Remet la même version, par exemple si un fichier est abîmé. Tes réglages et ton historique ne changent pas.')}>{t('Réinstaller la version {version}', { version: u.current })}</button>{/if}
      {#if u.installs}<button onclick={listVersions} disabled={searching || strictOffline} title={t('Liste les versions publiées que Scriibe peut vérifier, pour en installer une autre que la dernière (par exemple revenir de deux versions en arrière).')}>{t('Choisir une version')}</button>{/if}
      {#if u.installs && u.previous}<button onclick={revert} disabled={searching} title={t('Remet la version gardée par la dernière mise à jour, sans rien télécharger.')}>{t('Revenir à la version précédente ({version})', { version: u.previous })}</button>{/if}
    </div>
    {#if searching}<span class="muted">{t('Recherche…')}</span>{/if}
    {#if versions}
      <h3>{t('Versions que Scriibe peut installer')}</h3>
      {#if unreadable.length}
        <div class="warn">{t('GitHub n’a pas laissé lire ces versions (réseau ?) : {versions}. Réessaie plus tard.', { versions: unreadable.join(', ') })}</div>
      {/if}
      {#if !versions.some((v) => v.action !== 'reinstall') && !unreadable.length}
        <div class="muted">{t('Aucune autre version vérifiable n’est publiée pour l’instant.')}</div>
      {/if}
      {#if versions.some((v) => v.action !== 'reinstall')}
        <ul>
          {#each versions as v (v.version)}
            <li>
              <b>{v.version}</b> — « {v.title} » · {t('publiée le {date}', { date: v.date.slice(0, 10) })} · {mo(v.size)} ·
              {v.action === 'update' ? t('plus récente') : v.action === 'reinstall' ? t('version installée') : t('plus ancienne')}
              {#if v.action !== 'reinstall'}<button onclick={() => choose(v)} disabled={searching || strictOffline}>{t('Choisir')}</button>{/if}
            </li>
          {/each}
        </ul>
      {/if}
      <div class="muted">{t('Seules les versions signées par l’auteur depuis la 0.14.0 sont proposées. Pour une version plus ancienne, voir « Installer à la main une version d’avant la 0.14.0 » plus bas.')}</div>
    {/if}
    {#if found?.ok && found.goBack && found.installable}
      <div class="warn">
        <b>{t('Revenir à la version {version} ?', { version: found.version })}</b><br />
        {t('Publiée le {date} ·', { date: found.date })} <b>{mo(found.size)}</b> · {t('Source : {source}', { source: found.source })}<br />
        {t('Cette version est plus ancienne que la tienne ({current}). Ta version actuelle est gardée à côté, tu pourras y revenir ; elle ne te sera plus proposée toute seule.', { current: u.current })}
      </div>
      {#if found.settings}
        <fieldset>
          <legend>{t('Tes réglages')}</legend>
          <label><input type="radio" name="settings-choice" value="keep" bind:group={settingsChoice} />
            {t('Garder mes réglages actuels')}</label>
          {#if found.settings.snapshot}
            <label><input type="radio" name="settings-choice" value="snapshot" bind:group={settingsChoice} />
              {t('Reprendre ceux que j’avais en quittant cette version (du {date})', { date: snapshotDay(found.settings.snapshot.date) })}</label>
          {/if}
        </fieldset>
        {#if !found.settings.targetReadsCurrent}
          {#if found.settings.snapshot && settingsChoice === 'snapshot'}
            <div class="muted">{t('La version {version} ne sait pas lire tes réglages actuels : elle repartira de ceux que tu avais en la quittant ({date}). Tes réglages actuels restent sauvegardés.', { version: found.version, date: snapshotDay(found.settings.snapshot.date) })}</div>
          {:else if found.settings.snapshot}
            <div class="warn">{t('La version {version} ne sait pas lire tes réglages actuels : en les gardant, elle les affichera sans pouvoir enregistrer de changement. Reprendre ceux du {date} évite cela.', { version: found.version, date: snapshotDay(found.settings.snapshot.date) })}</div>
          {:else}
            <div class="warn">{t('La version {version} ne sait pas lire tes réglages actuels, et aucune sauvegarde de ses réglages n’existe : elle les affichera sans pouvoir enregistrer de changement.', { version: found.version })}</div>
          {/if}
        {/if}
        {#if settingsChoice === 'snapshot'}
          <div class="muted">{t('Les réglages repris remplacent ceux d’aujourd’hui (une copie de l’état actuel est gardée). Ton historique, ton dictionnaire et tes utilisateurs ne changent jamais.')}</div>
        {:else}
          <div class="muted">{t('Tes réglages actuels sont gardés. Ton historique, ton dictionnaire et tes utilisateurs ne changent jamais.')}</div>
        {/if}
      {/if}
      <div class="row"><button class="primary" onclick={() => install()} disabled={strictOffline}>{t('Revenir à cette version et redémarrer')}</button></div>
    {:else if found}
      {#if !found.ok}
        <div class="bad">{server(found.error)}</div>
      {:else}
        <div class="muted">
          {t('Dernière version :')} <b>{found.version}</b> — « {found.title} »<br />
          {#if found.installable}
            {t('Publiée le {date} ·', { date: found.date })} <b>{mo(found.size)}</b><br />
          {:else}
            {t('Publiée le {date}', { date: found.date })}<br />
          {/if}
          {t('Source : {source}', { source: found.source })}
        </div>
        {#if found.up_to_date}
          <div class="ok">{t('✔ Tu as déjà cette version.')}</div>
        {:else if found.manual}
          {@const link = found.release_url}
          <div class="warn">{t('Cette version se met à jour à la main : télécharge-la depuis sa page sur GitHub.')} <a href={found.release_url} onclick={(e) => openLink(e, link)}>{found.release_url}</a></div>
        {:else if found.unverifiable && u.installs}
          <div class="warn">{t('Version publiée, pas encore vérifiable : Scriibe ne l’installe pas. Réessaie plus tard.')}</div>
          <div class="muted">{server(found.unverifiable)}</div>
        {:else if found.installable}
          {#if found.refused}<div class="warn">{t('Cette version n’a pas démarré chez toi la dernière fois. Tu peux la réessayer.')}</div>{/if}
          <div class="row"><button class="primary" onclick={() => install()} disabled={strictOffline}>{found.refused ? t('Réessayer et redémarrer') : t('Installer et redémarrer')}</button></div>
        {:else if u.installs}
          <div class="warn">{t('Une version plus récente existe, mais elle ne contient pas encore de fichier pour ce système : réessaie plus tard.')}</div>
        {:else}
          <div class="warn">{t('Une version plus récente existe. Mets à jour à la main en suivant les étapes ci-dessous.')}</div>
        {/if}
      {/if}
    {/if}

    {#if settings.value}
      <div class="row">
        <label><input type="checkbox" checked={settings.value.checkUpdates} onchange={(e) => settings.change({ checkUpdates: e.currentTarget.checked })} />
          {t('Chercher automatiquement une nouvelle version (toutes les 6 heures)')}</label>
        {#if strictOffline}<span class="muted">{t('Sans effet tant que « Hors ligne strict » est coché.')}</span>{/if}
      </div>
    {/if}

    {#if u.progress.state === 'running'}
      <div class="bar"><div style="width: {percent(u.progress.done ?? 0, u.progress.total ?? 0)}%"></div></div>
      <span class="muted">{t('Téléchargement {done} / {total} ({percent} %)', { done: mo(u.progress.done ?? 0), total: mo(u.progress.total ?? 0), percent: percent(u.progress.done ?? 0, u.progress.total ?? 0) })}</span>
    {:else if u.progress.state === 'installed'}
      <div class="ok">{t('✔ Nouvelle version installée. Scriibe redémarre : une nouvelle fenêtre s’ouvre dans quelques secondes (celle-ci peut être fermée).')}</div>
    {:else if u.progress.state === 'reverting'}
      <div class="muted">{t('Retour à la version précédente en cours : Scriibe va redémarrer.')}</div>
    {:else if u.progress.state === 'failed'}
      <div class="bad">{t('Échec : {error}', { error: server(u.progress.error) })}</div>
    {/if}

    <!-- Le mode d'emploi est dans la carte des boutons qu'il explique (C3 tâche 1). -->
    <details id="update-guide" class="guide">
    <summary>{t('Comment ça marche ?')}</summary>
    <p>{t('Scriibe est amélioré de temps en temps. Cette page dit si une version plus récente que la tienne existe. Rien n’est jamais changé sans que tu le demandes.')}</p>
    <ul>
      <li><b>{t('Version installée')}</b> — {t('c’est le numéro de la version que tu utilises (par exemple 0.1.0). Il sert à la comparer avec la dernière version publiée.')}</li>
      <li><b>{t('Chercher une nouvelle version')}</b> — {t('Scriibe pose une seule question à GitHub, le site où il est publié : « quelle est la dernière version ? ». Rien de personnel ne part : ni tes dictées, ni tes textes, ni tes réglages.')}</li>
      <li><b>{t('Alerte automatique')}</b> — {t('la case est décochée au départ : Scriibe ne cherche alors que lorsque tu cliques. Cochée, il cherche tout seul au démarrage puis toutes les 6 heures. Quand une version plus récente existe, le bouton « Nouvelle version disponible » apparaît dans la barre latérale, et une ligne en haut du menu de l’icône.')}</li>
      <li><b>{t('Vérification')}</b> — {t('chaque version est signée par l’auteur. Avant d’installer, Scriibe vérifie cette signature, puis la taille et l’empreinte du fichier téléchargé : un fichier modifié en route, ou publié par quelqu’un d’autre, est refusé.')}</li>
      <li><b>{t('Tes données')}</b> — {t('l’historique, le dictionnaire, les modes et les réglages sont rangés à part, dans le dossier de données : une mise à jour n’y touche pas.')}</li>
    </ul>
    <h3>{t('Mettre à jour, pas à pas')}</h3>
    {#if u.installs}
      <ol>
        <li>{t('Clique sur « Chercher une nouvelle version » (plus haut dans cette carte).')}</li>
        <li>{t('Si la page écrit « Tu as déjà cette version », c’est terminé. Sinon, elle montre la version trouvée, sa date et sa taille.')}</li>
        <li>{t('Clique sur « Installer et redémarrer » et lis la fenêtre de confirmation : elle donne la taille et la source du téléchargement.')}</li>
        <li>{t('Confirme, puis attends : une barre montre le téléchargement. Scriibe remplace son programme et redémarre tout seul ; une nouvelle fenêtre s’ouvre au bout de quelques secondes, tu peux fermer l’ancienne.')}</li>
        <li>{t('Si quelque chose ne va pas, l’ancien programme est gardé à côté du nouveau, et le message d’échec dit pourquoi.')}</li>
        {#if u.mac}
          <li>{t('Sur Mac, les autorisations de macOS (Microphone, Surveillance de l’entrée, Contrôle de l’appareil et accès aux données) restent normalement acquises. Si macOS en redemande une, active-la de nouveau dans Réglages Système → Confidentialité et sécurité, puis relance Scriibe.')}</li>
        {/if}
      </ol>
      {#if u.mac}
        <p class="muted">{t('Première installation sur un Mac, avec toutes les étapes (avertissement de macOS, autorisations, moteurs) : fichier docs/INSTALLATION_MACOS.md du dépôt GitHub.')}</p>
      {/if}
    {:else}
      <p>{t('Sur ce système, Scriibe prévient mais n’installe pas encore à ta place : cherche la dernière version sur https://github.com/scarou/Scriibe/releases.')}</p>
    {/if}
    {#if u.installs}
      <h3>{t('Choisir une autre version')}</h3>
      <p>{t('« Choisir une version » liste les versions publiées que Scriibe peut vérifier (signées, depuis la 0.14.0). Tu peux en prendre une plus récente, la même (pour la réparer) ou une plus ancienne. Pour une plus ancienne, Scriibe demande ce que tu veux faire de tes réglages : garder les actuels, ou reprendre ceux que tu avais en quittant cette version. L’historique, le dictionnaire et les utilisateurs ne sont jamais touchés, et l’état actuel est sauvegardé avant tout changement.')}</p>
      <h3>{t('Installer à la main une version d’avant la 0.14.0')}</h3>
      <p>{t('Les versions d’avant la 0.14.0 n’ont pas de signature que Scriibe puisse vérifier : il ne les installe pas. Si tu veux quand même en remettre une :')}</p>
      <ol>
        <li>{t('Sauvegarde d’abord tes données ({carte:sauvegarde}).')}</li>
        <li>{t('Ouvre https://github.com/scarou/Scriibe/releases, choisis la version voulue et télécharge le fichier de ton système :')} {u.mac ? 'Scriibe-…-macos.zip' : u.windows ? 'scriibe-windows-x64.zip' : 'scriibe-linux-x64.zip'}.</li>
        <li>{t('Ferme Scriibe (icône de la barre des menus ou de la zone de notification → Quitter).')}</li>
        <li>{u.mac ? t('Décompresse le fichier et remplace Scriibe.app par celle du zip, là où elle est installée : le dossier Applications, ou celui de ton dossier personnel (~/Applications). Mets l’ancienne à la Corbeille.') : u.windows ? t('Décompresse le fichier et remplace scriibe.exe par celui du zip (garde l’ancien à côté si tu veux pouvoir le remettre).') : t('Décompresse le fichier et remplace scriibe par celui du zip (chmod +x scriibe), en gardant l’ancien à côté.')}</li>
        <li>{t('Relance Scriibe.')}</li>
      </ol>
      <p class="muted">{t('À savoir : ces anciennes versions n’ont ni le bouton « Revenir », ni la surveillance du démarrage, ni la vérification des fichiers ; elles lisent mal les réglages récents (elles les affichent sans pouvoir les changer), et ce qu’une version plus récente a ajouté à l’historique peut se perdre si elles le réécrivent (la sauvegarde de l’étape 1 le garde). Un retour vers une version signée se fait ensuite par une mise à jour normale.')}</p>
      <h3>{t('Revenir en arrière, ou réparer à la main')}</h3>
      <p>{t('Après une mise à jour, l’ancienne version est gardée à côté de la nouvelle. « Revenir à la version précédente » la remet en place. Si Scriibe ne démarre plus du tout, ferme-le puis tape la commande ci-dessous dans un terminal (aucune connexion n’est nécessaire ; « scriibe » seul n’est pas dans le PATH, il faut le chemin complet).')}{u.mac ? t(' Sur Mac, taper cette commande depuis le Terminal est sans danger : Scriibe se rouvre par « open », comme un double-clic, pour que macOS lui garde ses autorisations.') : ''}</p>
      <pre>{u.mac && u.program ? u.program.replace(/\.app\/.*$/, '.app/Contents/MacOS/Scriibe') : (u.program ?? 'scriibe')} revenir</pre>
      <p>{t('Si le programme a disparu (coupure de courant pendant une mise à jour) mais que l’ancien est encore là :')}</p>
      {#if u.mac}
        <p>{t('dans le dossier Applications, renomme Scriibe.app.old en Scriibe.app (enlève « .old »), puis ouvre Scriibe. Scriibe.app.old est l’ancienne application, gardée telle quelle : son nom finit par .old, donc macOS ne la prend pas pour une application et n’en fait pas une seconde Scriibe. Ne la lance pas et ne la supprime pas.')}</p>
      {:else if u.windows}
        <p>{t('dans le dossier de Scriibe, renomme scriibe.exe.old en scriibe.exe, puis lance-le.')}</p>
      {:else}
        <p>{t('dans le dossier de Scriibe, renomme scriibe.old en scriibe (mv scriibe.old scriibe), vérifie qu’il est exécutable (chmod +x scriibe), puis lance-le.')}</p>
      {/if}
    {/if}
    <p class="muted">{t('Si la recherche échoue, le message dit pourquoi (pas de connexion, GitHub qui limite les demandes…). Le Journal note les vérifications qui échouent ou qui trouvent une version.')}</p>
    </details>
  </Card>
{/if}

<style>
  .guide { margin-top: 12px; border-top: 1px solid var(--line); padding-top: 8px; }
  .guide > summary { cursor: pointer; font-weight: 600; }
</style>
