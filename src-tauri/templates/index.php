<?php
// Anvil created this page on first start. You can delete it or replace it with your own.
if (isset($_GET['info'])) {
    // Render phpinfo() as a page of its own so its styles don't clash with this page
    phpinfo();
    exit;
}

$root = dirname(__DIR__);
$settings = json_decode((string) @file_get_contents($root . '/anvil.json'), true) ?: [];

// Language and color scheme follow the Anvil settings, "system" falls back to the browser
$lang = $settings['language'] ?? 'system';
if ($lang !== 'de' && $lang !== 'en') {
    $lang = stripos($_SERVER['HTTP_ACCEPT_LANGUAGE'] ?? '', 'de') === 0 ? 'de' : 'en';
}
$theme = in_array($settings['theme'] ?? '', ['light', 'dark'], true) ? $settings['theme'] : null;

$t = [
    'de' => [
        'title' => 'Anvil läuft',
        'lead' => 'Jeder Ordner in www/ ist eine eigene Seite unter name.localhost. Keine hosts-Datei, keine Admin-Rechte.',
        'projects' => 'Projekte',
        'empty_title' => 'Noch keine Projekte',
        'empty' => 'Lege einen Ordner in <code>www/</code> an, zum Beispiel <code>www/shop</code>. Er ist dann sofort unter <code>http://shop.localhost</code> erreichbar.',
        'running' => 'läuft',
        'stopped' => 'gestoppt',
        'not_installed' => 'nicht installiert',
        'off' => 'aus',
        'on' => 'an',
        'services' => 'Dienste',
        'install_hint' => 'In Anvil unter Dienste installieren.',
        'host' => 'Hosts',
        'web' => 'Web',
        'pma' => 'phpMyAdmin',
        'pma_hint' => 'Die Datenbank läuft nicht. Starte sie in Anvil unter Dienste.',
        'mail' => 'Posteingang',
        'mail_hint' => 'Mailpit läuft nicht. Starte es in Anvil unter Dienste.',
        'info' => 'phpinfo()',
        'open' => 'Öffnen',
        'changed' => 'geändert',
        'footer' => 'Anvil hat diese Seite angelegt. Du kannst sie löschen oder durch eine eigene index.php ersetzen.',
        'ago' => ['jetzt', 'vor %d Min.', 'vor %d Std.', 'vor %d Tagen', 'gestern'],
    ],
    'en' => [
        'title' => 'Anvil is running',
        'lead' => 'Every folder in www/ is its own site at name.localhost. No hosts file, no admin rights.',
        'projects' => 'Projects',
        'empty_title' => 'No projects yet',
        'empty' => 'Create a folder in <code>www/</code>, for example <code>www/shop</code>. It is then available right away at <code>http://shop.localhost</code>.',
        'running' => 'running',
        'stopped' => 'stopped',
        'not_installed' => 'not installed',
        'off' => 'off',
        'on' => 'on',
        'services' => 'Services',
        'install_hint' => 'Install it in Anvil under Services.',
        'host' => 'Hosts',
        'web' => 'Web',
        'pma' => 'phpMyAdmin',
        'pma_hint' => 'The database is not running. Start it in Anvil under Services.',
        'mail' => 'Inbox',
        'mail_hint' => 'Mailpit is not running. Start it in Anvil under Services.',
        'info' => 'phpinfo()',
        'open' => 'Open',
        'changed' => 'changed',
        'footer' => 'Anvil created this page. You can delete it or replace it with your own index.php.',
        'ago' => ['just now', '%d min ago', '%d h ago', '%d days ago', 'yesterday'],
    ],
][$lang];

$h = fn ($s) => htmlspecialchars((string) $s, ENT_QUOTES);

function ago(int $time, array $words): string
{
    $s = max(0, time() - $time);
    if ($s < 60) return $words[0];
    if ($s < 3600) return sprintf($words[1], intdiv($s, 60));
    if ($s < 86400) return sprintf($words[2], intdiv($s, 3600));
    if ($s < 172800) return $words[4];
    return sprintf($words[3], intdiv($s, 86400));
}

/** Highest installed version in bin/<key>/, or the one chosen in Anvil */
function installed(string $root, string $key, ?string $chosen): ?string
{
    $dirs = array_map('basename', array_filter(glob("$root/bin/$key/*") ?: [], 'is_dir'));
    $dirs = array_values(array_filter($dirs, fn ($d) => $d[0] !== '.'));
    if (!$dirs) return null;
    if ($chosen && in_array($chosen, $dirs, true)) return $chosen;
    usort($dirs, 'version_compare');
    return end($dirs);
}

// Services
preg_match('~Apache/([\d.]+)~', $_SERVER['SERVER_SOFTWARE'] ?? '', $m);
$apache = $m[1] ?? null;

$dbKey = ($settings['database'] ?? 'mariadb') === 'mysql' ? 'mysql' : 'mariadb';
$dbName = $dbKey === 'mysql' ? 'MySQL' : 'MariaDB';
$dbPort = (int) ($settings['dbPort'] ?? 3306);
$dbVersion = installed($root, $dbKey, $settings[$dbKey . 'Version'] ?? null);
$dbUp = false;
if ($dbVersion && ($sock = @fsockopen('127.0.0.1', $dbPort, $errno, $errstr, 0.25))) {
    $dbUp = true;
    fclose($sock);
}

$pma = installed($root, 'phpmyadmin', $settings['phpmyadminVersion'] ?? null);

// Mailpit catches PHP's mail(); its web interface runs on a port of its own
$mailVersion = installed($root, 'mailpit', $settings['mailpitVersion'] ?? null);
$mailPort = (int) ($settings['mailUiPort'] ?? 8025);
$smtpPort = (int) ($settings['smtpPort'] ?? 1025);
$mailUp = false;
if ($mailVersion && ($sock = @fsockopen('127.0.0.1', $mailPort, $errno, $errstr, 0.25))) {
    $mailUp = true;
    fclose($sock);
}
$mailUrl = 'http://localhost:' . $mailPort . '/';
$xdebug = extension_loaded('xdebug') ? (ini_get('xdebug.mode') ?: 'develop') : null;
$opcache = function_exists('opcache_get_status') && ini_get('opcache.enable');

// Projects
$port = ($_SERVER['SERVER_PORT'] ?? 80) == 80 ? '' : ':' . $_SERVER['SERVER_PORT'];
$projects = [];
foreach (glob(__DIR__ . '/*', GLOB_ONLYDIR) ?: [] as $dir) {
    $name = basename($dir);
    $kind = match (true) {
        is_file("$dir/artisan") => 'Laravel',
        is_file("$dir/bin/console") && is_file("$dir/symfony.lock") => 'Symfony',
        is_file("$dir/wp-config.php") || is_file("$dir/wp-load.php") => 'WordPress',
        is_file("$dir/composer.json") => 'Composer',
        is_file("$dir/package.json") => 'Node',
        default => null,
    };
    $projects[] = ['name' => $name, 'kind' => $kind, 'time' => filemtime($dir)];
}
usort($projects, fn ($a, $b) => $b['time'] <=> $a['time']);

$light = '--steel:#e9ecf1;--steel-2:#e1e5ec;--face:#fbfcfd;--face-hi:#f0f2f6;--well:#e4e8ee;--line:#d2d8e2;--line-hi:#b9c2d0;--text:#141a25;--muted:#546074;--faint:#8790a2;--heat-2:#ef6424;--heat-3:#f5871c;--heat-4:#f4ab2a;--accent:#c4560f;--hot:#c27a06;--ink:#2b1102;--ember:rgb(226 102 26 / .28);--forge:rgb(245 135 28 / .14);--cold:#c6cdd8;--straw:#a47d1c;--bronze:#a85f2c;--violet:#6d4fc4;--blue:#2f6bd0;--edge-hi:rgb(255 255 255 / .9);--edge-lo:rgb(20 30 50 / .12);color-scheme:light;';
?>
<!doctype html>
<html lang="<?= $lang ?>"<?= $theme ? ' data-theme="' . $theme . '"' : '' ?>>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Anvil</title>
<link rel="icon" href="data:image/svg+xml,<?= rawurlencode('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" rx="7" fill="#111925"/><path fill="#5a6782" d="M4 13.5c3-.8 5-1 7-1h16c.6 0 1 .4 1 1v3c0 .6-.4 1-1 1h-4c-2 .6-2.5 2-2.5 4 0 1.2 2 1.8 4 2 .6.1 1 .4 1 1v1.5c0 .6-.4 1-1 1H9.5c-.6 0-1-.4-1-1V25c0-.6.4-.9 1-1 2-.2 4-.8 4-2 0-2-.5-3.2-2-3.8-2.6-1-4.8-2.6-7.5-3.4Z"/><rect x="15.5" y="9.5" width="7" height="3" rx="1" fill="#ff8a24"/></svg>') ?>">
<style>
    /* Design "Forge": cold blued steel, and whatever runs glows like heated metal */
    :root {
        --steel: #0d131c;
        --steel-2: #111925;
        --face: #172030;
        --face-hi: #1e293b;
        --well: #0a0f17;
        --line: #243044;
        --line-hi: #34435c;
        --text: #e9edf4;
        --muted: #8f9aae;
        --faint: #5d6a80;
        --heat-2: #e2481c;
        --heat-3: #ff8a24;
        --heat-4: #ffc04d;
        --accent: #ff9a32;
        --hot: #ffbf47;
        --ink: #2b1102;
        --ember: rgb(255 120 30 / .38);
        --forge: rgb(255 100 30 / .13);
        --cold: #2a3549;
        --straw: #d9b45a;
        --bronze: #cf8a55;
        --violet: #9d82e6;
        --blue: #5b95ec;
        --edge-hi: rgb(255 255 255 / .05);
        --edge-lo: rgb(0 0 0 / .45);
        --glow: linear-gradient(100deg, var(--heat-2), var(--heat-3) 45%, var(--heat-4));

        --sans: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
        --display: "Bahnschrift SemiCondensed", "Bahnschrift", "Segoe UI Variable Display", sans-serif;
        --mono: "Cascadia Code", "Cascadia Mono", Consolas, monospace;
        --ease: cubic-bezier(.16, 1, .3, 1);
        color-scheme: dark;
    }
    :root[data-theme="light"] { <?= $light ?> }
    @media (prefers-color-scheme: light) { :root:not([data-theme]) { <?= $light ?> } }

    * { box-sizing: border-box; }
    html { background: var(--steel); }
    body {
        position: relative;
        margin: 0;
        min-height: 100vh;
        overflow-x: hidden;
        font: 400 1rem/1.55 var(--sans);
        color: var(--text);
        background:
            radial-gradient(70rem 32rem at 18% -6rem, var(--forge), transparent 70%),
            var(--steel);
        -webkit-font-smoothing: antialiased;
    }
    a { color: inherit; }
    code {
        font: .9em var(--mono);
        background: var(--well);
        padding: .1em .4em;
        border-radius: 5px;
    }
    ::selection { background: color-mix(in srgb, var(--heat-3) 35%, transparent); }
    :focus-visible { outline: 2px solid var(--heat-4); outline-offset: 3px; border-radius: 8px; }

    main {
        position: relative;
        z-index: 1;
        max-width: 62rem;
        margin: 0 auto;
        padding: clamp(2rem, 7vw, 5rem) clamp(1.25rem, 4vw, 2.5rem) 3rem;
    }

    /* Hero: the anvil with its glowing workpiece next to the headline */
    .hero {
        display: grid;
        grid-template-columns: auto 1fr;
        align-items: center;
        gap: clamp(1.25rem, 4vw, 2.75rem);
    }
    .anvil { width: clamp(5.5rem, 15vw, 9.5rem); height: auto; overflow: visible; }
    .anvil .work { filter: drop-shadow(0 0 18px rgb(255 140 40 / .85)); }
    .anvil .spark { stroke: var(--heat-4); stroke-width: 10; stroke-linecap: round; transform-box: fill-box; transform-origin: 50% 100%; opacity: 0; }

    h1 {
        margin: 0;
        font: 700 clamp(2.75rem, 8.5vw, 5.75rem)/.95 var(--display);
        letter-spacing: -.01em;
        /* The headline is metal fresh from the fire: it glows, then settles to a warm white */
        background: linear-gradient(100deg, var(--text) 0 40%, var(--heat-4) 50%, var(--heat-3) 56%, var(--text) 66%) 0 0 / 300% 100%;
        background-position: 0 0;
        -webkit-background-clip: text;
        background-clip: text;
        color: transparent;
    }
    .lead {
        max-width: 34rem;
        margin: 1rem 0 0;
        color: var(--muted);
        font-size: 1.0625rem;
    }

    h2.section {
        display: flex;
        align-items: baseline;
        gap: .6rem;
        margin: clamp(2.5rem, 6vw, 3.5rem) 0 .9rem .15rem;
        font: 700 1.625rem/1.1 var(--display);
    }
    h2.section span { font: 600 1.125rem var(--display); color: var(--faint); }

    /* Services: one ingot per service. Its settings and its action live inside it */
    .services {
        display: grid;
        grid-template-columns: repeat(auto-fit, minmax(13.5rem, 1fr));
        gap: .75rem;
        margin: 0;
        padding: 0;
        list-style: none;
    }
    .svc {
        --tint: var(--violet);
        position: relative;
        display: flex;
        flex-direction: column;
        padding: 1rem 1.1rem 1.1rem 1.25rem;
        overflow: hidden;
        background: var(--face);
        border: 1px solid var(--line);
        border-radius: 14px;
        box-shadow: inset 0 1px 0 var(--edge-hi);
    }
    .svc::before {
        content: "";
        position: absolute;
        inset: 0 auto 0 0;
        width: 4px;
        background: var(--cold);
    }
    .svc.on { border-color: color-mix(in srgb, var(--heat-3) 28%, var(--line)); }
    .svc.on::before { background: linear-gradient(180deg, var(--heat-2), var(--heat-4) 50%, var(--heat-2)); box-shadow: 0 0 14px 2px var(--ember); }
    .svc.on::after {
        content: "";
        position: absolute;
        inset: 0;
        background: radial-gradient(90% 70% at 0% 0%, rgb(255 140 40 / .14), transparent 70%);
        pointer-events: none;
    }
    .svc > * { position: relative; z-index: 1; }

    .svc header { display: flex; align-items: center; gap: .75rem; }
    .mark {
        display: grid;
        place-items: center;
        flex: none;
        width: 2.5rem; height: 2.5rem;
        border-radius: 11px;
        background: color-mix(in srgb, var(--tint) 13%, var(--well));
        border: 1px solid color-mix(in srgb, var(--tint) 30%, transparent);
        color: var(--tint);
        font: 700 1rem var(--display);
    }
    .svc.on .mark { background: var(--glow); border-color: transparent; color: var(--ink); box-shadow: 0 0 18px -2px var(--ember); }
    .svc h3 { margin: 0; font: 600 1.1875rem/1.15 var(--display); }
    .state {
        display: flex;
        align-items: center;
        gap: .4rem;
        font-size: .8125rem;
        color: var(--faint);
    }
    .state::before { content: ""; width: 7px; height: 7px; border-radius: 50%; background: var(--cold); }
    .svc.on .state { color: var(--hot); }
    .svc.on .state::before { background: var(--heat-4); box-shadow: 0 0 8px 1px var(--heat-3); }

    /* Readouts: label left, value right, like the stamp on a bar of steel */
    .facts { margin: .9rem 0 0; padding: .7rem 0 0; border-top: 1px solid var(--line); }
    .facts div { display: flex; justify-content: space-between; align-items: baseline; gap: 1rem; padding: .18rem 0; }
    .facts dt { font-size: .875rem; color: var(--muted); }
    .facts dd {
        margin: 0;
        min-width: 0;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
        font: 500 .8125rem var(--mono);
        font-variant-numeric: tabular-nums;
    }
    .facts dd.off { color: var(--faint); }
    .facts dt.none { color: var(--faint); }

    /* The card's action sits at its foot, all of them on one line across the row */
    .act {
        display: flex;
        align-items: center;
        justify-content: space-between;
        margin-top: auto;
        padding-top: 1rem;
        font-weight: 600;
        font-size: .9375rem;
        color: var(--text);
        text-decoration: none;
    }
    .act span {
        display: flex;
        align-items: center;
        justify-content: space-between;
        width: 100%;
        height: 2.4rem;
        white-space: nowrap;
        padding: 0 .9rem;
        border-radius: 10px;
        background: var(--well);
        border: 1px solid var(--line);
        transition: background .15s, border-color .15s, color .15s, box-shadow .25s;
    }
    .act span::after { content: "→"; color: var(--faint); transition: transform .3s var(--ease), color .15s; }
    a.act:hover span, a.act:focus-visible span {
        border-color: color-mix(in srgb, var(--heat-3) 45%, var(--line));
        background: color-mix(in srgb, var(--heat-3) 9%, var(--well));
        box-shadow: 0 0 18px -6px var(--ember);
    }
    a.act:hover span::after, a.act:focus-visible span::after { color: var(--accent); transform: translateX(3px); }
    a.act:focus-visible { outline: none; }
    a.act:focus-visible span { outline: 2px solid var(--heat-4); outline-offset: 2px; }
    .act[aria-disabled="true"] { color: var(--faint); cursor: default; }
    .act[aria-disabled="true"] span::after { content: none; }

    /* Projects: one bar of steel per folder; it heats up when you aim at it */
    .projects { list-style: none; margin: 0; padding: 0; display: grid; gap: .5rem; }
    .project a {
        position: relative;
        display: grid;
        grid-template-columns: 1fr auto;
        align-items: center;
        gap: 1rem;
        padding: 1rem 1.25rem 1rem 1.5rem;
        overflow: hidden;
        text-decoration: none;
        background: var(--face);
        border: 1px solid var(--line);
        border-radius: 14px;
        box-shadow: inset 0 1px 0 var(--edge-hi);
        transition: border-color .3s, transform .3s var(--ease);
    }
    .project a::before {
        content: "";
        position: absolute;
        inset: 0;
        background: radial-gradient(70% 180% at 0% 50%, rgb(255 140 40 / .14), transparent 65%);
        opacity: 0;
        transition: opacity .5s;
    }
    .project a::after {
        content: "";
        position: absolute;
        inset: 0 auto 0 0;
        width: 4px;
        background: var(--glow);
        box-shadow: 0 0 14px 2px var(--ember);
        transform: scaleY(0);
        transition: transform .35s var(--ease);
    }
    .project a:hover, .project a:focus-visible { border-color: color-mix(in srgb, var(--heat-3) 35%, var(--line)); transform: translateX(3px); }
    .project a:hover::before, .project a:focus-visible::before { opacity: 1; }
    .project a:hover::after, .project a:focus-visible::after { transform: scaleY(1); }
    .project a:focus-visible { outline-offset: 2px; border-radius: 14px; }
    .host {
        position: relative;
        min-width: 0;
        font: 600 clamp(1.25rem, 3vw, 1.6rem)/1.2 var(--display);
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }
    .tld { color: var(--faint); font-weight: 400; }
    .meta {
        display: block;
        margin-top: .2rem;
        font: 400 .875rem var(--sans);
        color: var(--muted);
    }
    .kind {
        margin-left: .5rem;
        padding: .1rem .55rem;
        font-size: .8125rem;
        border-radius: 999px;
        background: var(--well);
        color: var(--text);
    }
    .open {
        position: relative;
        font-weight: 600;
        font-size: .9375rem;
        color: var(--muted);
        transition: color .2s;
    }
    .project a:hover .open, .project a:focus-visible .open { color: var(--accent); }

    /* Empty: a mould waiting for its first piece */
    .slot {
        padding: 2rem 1.75rem;
        border: 2px dashed var(--line-hi);
        border-radius: 14px;
    }
    .slot h3 { margin: 0 0 .35rem; font: 600 1.25rem var(--display); }
    .slot p { margin: 0; max-width: 36rem; color: var(--muted); }

    footer {
        margin: 3rem .15rem 0;
        font-size: .875rem;
        color: var(--faint);
    }

    /* Sparks drifting up from the bottom of the page, behind the content */
    .embers { position: fixed; inset: 0; z-index: 0; overflow: hidden; pointer-events: none; }
    .embers::after {
        content: "";
        position: absolute;
        left: -10%; right: -10%; bottom: -30vh;
        height: 55vh;
        background: radial-gradient(closest-side, var(--forge), transparent);
    }
    .embers i {
        position: absolute;
        bottom: -1rem;
        left: var(--x);
        width: var(--s, 3px); height: var(--s, 3px);
        border-radius: 50%;
        background: var(--heat-4);
        box-shadow: 0 0 6px 1px var(--heat-3);
        opacity: 0;
    }

    /* One orchestrated moment on load: the headline glows and cools, the sparks fly */
    @media (prefers-reduced-motion: no-preference) {
        h1 { animation: quench 2.4s .2s var(--ease) both; }
        @keyframes quench {
            from { background-position: 100% 0; }
            to { background-position: 0 0; }
        }
        .anvil .spark { animation: spark 1.8s var(--ease) infinite; }
        .anvil .spark:nth-of-type(2) { animation-delay: .5s; }
        .anvil .spark:nth-of-type(3) { animation-delay: 1s; }
        @keyframes spark {
            0% { opacity: 0; transform: translateY(18px) scaleY(.4); }
            25% { opacity: 1; }
            100% { opacity: 0; transform: translateY(-30px) scaleY(1); }
        }
        .anvil .work { animation: work 3.4s ease-in-out infinite; }
        @keyframes work { 50% { filter: drop-shadow(0 0 30px rgb(255 160 50 / 1)); } }
        .embers i { animation: rise var(--d, 9s) linear var(--delay, 0s) infinite; }
        @keyframes rise {
            0% { opacity: 0; transform: translate(0, 0); }
            10% { opacity: .9; }
            100% { opacity: 0; transform: translate(var(--drift, 2rem), -85vh); }
        }
        .services .svc, .project, .slot { animation: forge-in .6s var(--ease) both; animation-delay: calc(.35s + var(--i, 0) * 55ms); }
        @keyframes forge-in { from { opacity: 0; transform: translateY(.75rem); } }
    }
    @media (prefers-reduced-motion: reduce) {
        h1 { background: none; color: var(--text); }
        .anvil .spark { opacity: 1; }
        .embers i { display: none; }
    }

    @media (max-width: 40rem) {
        .hero { grid-template-columns: 1fr; }
        .open { display: none; }
        .project a { grid-template-columns: 1fr; }
    }
</style>
</head>
<body>
<div class="embers" aria-hidden="true">
    <?php foreach ([[8, 11, 0, 3], [17, 8, 2.5, 2], [26, 13, 5, 3], [37, 9, 1, 2], [48, 12, 6.5, 3], [58, 10, 3.2, 2], [67, 14, 8, 3], [76, 9, 4.4, 2], [85, 12, 1.8, 3], [93, 10, 7, 2]] as [$x, $d, $delay, $size]): ?>
        <i style="--x: <?= $x ?>%; --d: <?= $d ?>s; --delay: <?= $delay ?>s; --s: <?= $size ?>px; --drift: <?= $x % 2 ? '-' : '' ?><?= 1 + $x % 3 ?>rem"></i>
    <?php endforeach; ?>
</div>

<main>
    <section class="hero" aria-labelledby="title">
        <svg class="anvil" viewBox="60 60 392 330" aria-hidden="true">
            <defs>
                <linearGradient id="hot" x1="0" x2="1"><stop offset="0" stop-color="#e2481c"/><stop offset=".5" stop-color="#ff8a24"/><stop offset="1" stop-color="#ffd36e"/></linearGradient>
                <linearGradient id="steel" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#6a7894"/><stop offset="1" stop-color="#3a4560"/></linearGradient>
            </defs>
            <g transform="translate(0 14)">
                <path fill="url(#steel)" d="M 70 186 C 108 176, 132 174, 154 174 L 426 174 Q 436 174 436 184 L 436 228 Q 436 238 426 238 L 364 238 C 340 246, 332 266, 332 292 L 332 300 C 332 318, 362 326, 394 330 Q 404 332 404 342 L 404 362 Q 404 372 394 372 L 166 372 Q 156 372 156 362 L 156 342 Q 156 332 166 330 C 198 326, 228 318, 228 300 L 228 292 C 228 266, 220 250, 196 242 C 150 228, 112 204, 70 192 Z"/>
                <rect class="work" x="252" y="146" width="104" height="28" rx="10" fill="url(#hot)"/>
                <line class="spark" x1="270" y1="122" x2="256" y2="96"/>
                <line class="spark" x1="306" y1="116" x2="306" y2="84"/>
                <line class="spark" x1="342" y1="122" x2="358" y2="96"/>
            </g>
        </svg>
        <div>
            <h1 id="title"><?= $h($t['title']) ?></h1>
            <p class="lead"><?= $h($t['lead']) ?></p>
        </div>
    </section>

    <h2 class="section"><?= $h($t['services']) ?></h2>

    <ul class="services">
        <li class="svc on" style="--tint: var(--straw); --i: 0">
            <header>
                <span class="mark" aria-hidden="true">Ap</span>
                <div><h3>Apache</h3><span class="state"><?= $t['running'] ?></span></div>
            </header>
            <dl class="facts">
                <div><dt>Version</dt><dd><?= $h($apache ?? '–') ?></dd></div>
                <div><dt>Port</dt><dd><?= $h($_SERVER['SERVER_PORT'] ?? 80) ?></dd></div>
                <div><dt><?= $t['host'] ?></dt><dd>*.localhost</dd></div>
            </dl>
        </li>

        <li class="svc on" style="--tint: var(--violet); --i: 1">
            <header>
                <span class="mark" aria-hidden="true">Php</span>
                <div><h3>PHP</h3><span class="state"><?= $t['running'] ?></span></div>
            </header>
            <dl class="facts">
                <div><dt>Version</dt><dd><?= $h(PHP_VERSION) ?></dd></div>
                <div><dt>Xdebug</dt><dd<?= $xdebug ? '' : ' class="off"' ?>><?= $xdebug ? $h(str_replace(',', ', ', $xdebug)) : $t['off'] ?></dd></div>
                <div><dt>OPcache</dt><dd<?= $opcache ? '' : ' class="off"' ?>><?= $opcache ? $t['on'] : $t['off'] ?></dd></div>
                <div><dt>memory_limit</dt><dd><?= $h(ini_get('memory_limit')) ?></dd></div>
            </dl>
            <a class="act" href="?info"><span><?= $h($t['info']) ?></span></a>
        </li>

        <li class="svc<?= $dbUp ? ' on' : '' ?>" style="--tint: var(--blue); --i: 2">
            <header>
                <span class="mark" aria-hidden="true"><?= $dbKey === 'mysql' ? 'My' : 'Ma' ?></span>
                <div><h3><?= $dbName ?></h3><span class="state"><?= !$dbVersion ? $t['not_installed'] : ($dbUp ? $t['running'] : $t['stopped']) ?></span></div>
            </header>
            <dl class="facts">
                <?php if ($dbVersion): ?>
                    <div><dt>Version</dt><dd><?= $h($dbVersion) ?></dd></div>
                    <div><dt>Port</dt><dd><?= $dbPort ?></dd></div>
                    <div><dt>Host</dt><dd>127.0.0.1</dd></div>
                <?php else: ?>
                    <div><dt class="none"><?= $h($t['install_hint']) ?></dt></div>
                <?php endif; ?>
            </dl>
            <?php if ($pma && $dbUp): ?>
                <a class="act" href="/phpmyadmin/"><span><?= $h($t['pma']) ?></span></a>
            <?php elseif ($pma && $dbVersion): ?>
                <span class="act" aria-disabled="true" title="<?= $h($t['pma_hint']) ?>"><span><?= $h($t['pma']) ?></span></span>
            <?php endif; ?>
        </li>

        <li class="svc<?= $mailUp ? ' on' : '' ?>" style="--tint: var(--bronze); --i: 3">
            <header>
                <span class="mark" aria-hidden="true">Mp</span>
                <div><h3>Mailpit</h3><span class="state"><?= !$mailVersion ? $t['not_installed'] : ($mailUp ? $t['running'] : $t['stopped']) ?></span></div>
            </header>
            <dl class="facts">
                <?php if ($mailVersion): ?>
                    <div><dt>Version</dt><dd><?= $h($mailVersion) ?></dd></div>
                    <div><dt>SMTP</dt><dd><?= $smtpPort ?></dd></div>
                    <div><dt><?= $t['web'] ?></dt><dd><?= $mailPort ?></dd></div>
                <?php else: ?>
                    <div><dt class="none"><?= $h($t['install_hint']) ?></dt></div>
                <?php endif; ?>
            </dl>
            <?php if ($mailUp): ?>
                <a class="act" href="<?= $h($mailUrl) ?>"><span><?= $h($t['mail']) ?></span></a>
            <?php elseif ($mailVersion): ?>
                <span class="act" aria-disabled="true" title="<?= $h($t['mail_hint']) ?>"><span><?= $h($t['mail']) ?></span></span>
            <?php endif; ?>
        </li>
    </ul>

    <h2 class="section"><?= $h($t['projects']) ?><?php if ($projects): ?> <span><?= count($projects) ?></span><?php endif; ?></h2>

    <?php if (!$projects): ?>
        <div class="slot" style="--i: 4">
            <h3><?= $h($t['empty_title']) ?></h3>
            <p><?= $t['empty'] ?></p>
        </div>
    <?php else: ?>
        <ul class="projects">
            <?php foreach ($projects as $i => $p): ?>
                <li class="project" style="--i: <?= min($i + 4, 16) ?>">
                    <a href="http://<?= $h($p['name']) ?>.localhost<?= $port ?>/">
                        <span class="host">
                            <?= $h($p['name']) ?><span class="tld">.localhost<?= $port ?></span>
                            <span class="meta">
                                www/<?= $h($p['name']) ?>, <?= $t['changed'] ?> <?= ago($p['time'], $t['ago']) ?>
                                <?php if ($p['kind']): ?><span class="kind"><?= $p['kind'] ?></span><?php endif; ?>
                            </span>
                        </span>
                        <span class="open"><?= $h($t['open']) ?></span>
                    </a>
                </li>
            <?php endforeach; ?>
        </ul>
    <?php endif; ?>

    <footer><?= $h($t['footer']) ?></footer>
</main>
</body>
</html>
