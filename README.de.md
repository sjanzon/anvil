# Anvil

[English](README.md) · **Deutsch**

Eine portable Entwicklungsumgebung für Windows. Anvil startet Apache, PHP, MariaDB, MySQL, PostgreSQL, phpMyAdmin, Adminer,
Mailpit, Composer und Node.js ohne Installation und ohne Administratorrechte. Alles liegt im Ordner neben `anvil.exe`: Ordner
verschieben, starten, fertig.

![Die Seite „Dienste“ mit laufendem Apache, MariaDB und PostgreSQL](docs/images/de/services.png)

**Inhalt:** [Funktionen](#funktionen) · [Erste Schritte](#erste-schritte) · [Adressen](#adressen) · [Ordner](#ordner) ·
[Sicherheit und Datenschutz](#sicherheit-und-datenschutz) · [Bekannte Einschränkungen](#bekannte-einschränkungen) ·
[Aus dem Quellcode bauen](#aus-dem-quellcode-bauen) · [Mitmachen](#mitmachen) · [Lizenz](#lizenz)

## Funktionen

### Jeder Ordner ist eine eigene Seite

Jeder Ordner in `www\` ist unter einer eigenen Adresse erreichbar: Aus `www\shop\` wird `http://shop.localhost`, ohne Eintrag in
der hosts-Datei. HTTPS lässt sich in den Einstellungen einschalten, Anvil erzeugt dafür eine eigene lokale
Zertifizierungsstelle.

![Die Projektliste mit den Adressen](docs/images/de/projects.png)

### Mehrere Versionen nebeneinander

Lade die benötigten Versionen herunter und wechsle per Klick zwischen ihnen. Prüfsummen werden kontrolliert, sofern der
Hersteller sie veröffentlicht. Du kannst auch eine ZIP-Datei auf das Fenster ziehen oder in `install\` legen, Anvil erkennt das
Paket selbst.

![Die Seite „Pakete“ mit mehreren installierten PHP-Versionen](docs/images/de/packages.png)

### Eingebauter Datei-Editor

Bearbeite Dateien mit Tabs, Syntax-Hervorhebung und Suchen/Ersetzen oder öffne das Projekt in VS Code, im Explorer oder im
Terminal. Das Terminal hat PHP, Composer, Node.js und die Datenbank-Clients im `PATH`, dein System-`PATH` bleibt unverändert.

![Der Editor mit dem Dateibaum eines Projekts](docs/images/de/editor.png)

### Konfigurieren ohne Konfigurationsdateien

Ändere die wichtigsten Werte von `php.ini`, `httpd.conf`, `my.ini` und PostgreSQL in der Oberfläche, schalte Extensions und
Apache-Module ein und aus und richte Xdebug ein, das passend zur PHP-Version heruntergeladen wird. Für alles Weitere gibt es
eigene Vorlagen in `templates\`.

![Die Seite „PHP“ mit Xdebug und php.ini-Werten](docs/images/de/php.png)

### Außerdem

- Alle Logdateien live, mit Filter und Hervorhebung
- Mailpit fängt die E-Mails deiner Projekte ab
- phpMyAdmin und Adminer melden sich automatisch an
- Helles und dunkles Design, Deutsch und Englisch
- Ausführliche Hilfe auf jeder Seite (`F1`)
- Offline-Modus ganz ohne Internetzugriff

![Die Seite „Dienste“ im hellen Design](docs/images/de/light.png)

Die Screenshots zeigen Beispieldaten.

## Erste Schritte

Benötigt werden Windows 10 oder 11 (64 Bit) und Microsoft Edge WebView2, das in aktuellen Windows-Versionen bereits enthalten
ist. Anvil prüft, ob die Microsoft Visual C++ Runtime aktuell genug ist, und bietet bei Bedarf die Installation an. Nur dieser
Schritt braucht Administratorrechte.

1. Lade die ZIP-Datei von den [Releases](../../releases) herunter oder [baue Anvil selbst](#aus-dem-quellcode-bauen).
2. Entpacke sie in einen eigenen, leeren Ordner, zum Beispiel `C:\Anvil`. Meide schreibgeschützte Orte wie `C:\Program Files`.
3. Starte `anvil.exe`. Eine kurze Einführung stellt die Bereiche vor.
4. Lade unter **Pakete** Apache, PHP und eine Datenbank herunter.
5. Starte die Server unter **Dienste**.

`anvil.exe` ist nicht signiert, deshalb zeigt Windows eventuell eine Warnung. Klicke dann auf „Weitere Informationen“ und
„Trotzdem ausführen“.

Das Schließen des Fensters blendet Anvil nur in den Infobereich aus, die Dienste laufen weiter. „Anvil beenden“ im Tray-Menü
beendet alles.

**Deinstallieren:** Falls aktiviert, schalte in den Einstellungen „Mit Windows starten“ aus und wähle beim HTTPS-Zertifikat
„Vertrauen entziehen“. Beende dann Anvil und lösche den Ordner.

## Adressen

| Adresse | Inhalt |
|---|---|
| `http://localhost` | Ordner `www\` |
| `http://projekt.localhost` | Ordner `www\projekt\` |
| `http://localhost/phpmyadmin` | phpMyAdmin |
| `http://localhost/adminer` | Adminer für MariaDB, MySQL und PostgreSQL |
| `http://localhost:8025` | Mailpit |
| `localhost:1025` | SMTP für E-Mails aus PHP |
| `localhost:3306` | MariaDB oder MySQL, Benutzer `root`, kein Passwort |
| `localhost:5432` | PostgreSQL, Benutzer `postgres`, kein Passwort |

Alle Ports lassen sich unter **Dienste** ändern. Sollen MariaDB und MySQL gleichzeitig laufen, braucht eine von beiden einen
anderen Port.

## Ordner

Anvil legt diese Ordner neben `anvil.exe` an:

| Ordner | Inhalt |
|---|---|
| `bin` | Installierte Programme |
| `data` | Datenbankdateien, ein Ordner pro Versionsreihe |
| `etc` | Erzeugte Konfiguration und Zertifikate |
| `www` | Deine Projekte |
| `logs` | Protokolle aller Dienste |
| `templates` | Eigene Konfigurationsvorlagen |
| `install` | Hier abgelegte ZIP-Dateien werden automatisch installiert |
| `tmp` | Temporäre Dateien |
| `anvil.json` | Alle Einstellungen |

## Sicherheit und Datenschutz

**Anvil ist für die lokale Entwicklung gedacht, nicht für öffentliche Server.**

- Die Datenbankbenutzer haben kein Passwort. Datenbanken und Mailpit lauschen nur auf `127.0.0.1`, phpMyAdmin und Adminer nehmen
  nur Anfragen vom eigenen Rechner an.
- Apache lauscht auf allen Netzwerkschnittstellen. Wenn die Windows-Firewall es erlaubt, können andere Geräte im Netzwerk den
  Inhalt von `www\` aufrufen.
- Der Schlüssel der lokalen Zertifizierungsstelle liegt in `etc\ssl`. Gib diesen Ordner nie weiter, erst recht nicht, wenn Windows
  dem Zertifikat vertraut.
- Anvil braucht kein Konto und sendet keine Nutzungsdaten. Es geht online, um die Liste der verfügbaren Versionen zu laden, auch
  beim Start, und um Pakete herunterzuladen. Der Offline-Modus schaltet das ab.

## Bekannte Einschränkungen

- Anvil läuft nur unter Windows (x64).
- Fehlermeldungen, die von Windows selbst stammen, erscheinen in der Sprache von Windows.

## Aus dem Quellcode bauen

Du brauchst Windows, [Node.js](https://nodejs.org/), [Rust](https://rustup.rs/) und die
[Voraussetzungen von Tauri](https://tauri.app/start/prerequisites/) (Microsoft C++ Build Tools und WebView2).

```powershell
npm install
npm run tauri dev
```

Debug-Builds verwenden den Ordner `runtime\` im Repository statt des Ordners von `anvil.exe`. Mit der Umgebungsvariable
`ANVIL_ROOT` lässt sich ein anderer wählen.

| Befehl | Zweck |
|---|---|
| `npm run build:portable` | `src-tauri\target\release\anvil.exe` bauen |
| `npm run check` | Typen der Oberfläche prüfen |
| `cargo test` in `src-tauri` | Tests des Backends ausführen |

| Ordner | Inhalt |
|---|---|
| `src` | Oberfläche (Svelte 5, TypeScript) |
| `src-tauri/src` | Backend (Rust, Tauri 2) |
| `src-tauri/templates` | Vorlagen für die Konfigurationsdateien und die Startseite |
| `scripts` | Sammelt die Lizenzen der enthaltenen Bibliotheken für das Release-Archiv |
| `docs/release` | Textdateien für das Release-Archiv |
| `docs/images` | Bilder für die READMEs |

## Mitmachen

Fehlerberichte und Vorschläge sind in den [Issues](../../issues) willkommen. Nenne bei Fehlern bitte deine Windows-Version, die
Versionen der betroffenen Pakete und das passende Log. Codekommentare und Commit-Nachrichten sind auf Englisch.

## Lizenz

Copyright © 2026 Sven Janzon

Anvil ist freie Software: Du kannst es unter den Bedingungen der GNU General Public License, wie von der Free Software
Foundation veröffentlicht, weitergeben und/oder verändern, entweder gemäß Version 3 der Lizenz oder (nach deiner Wahl) jeder
späteren Version. Die Veröffentlichung erfolgt ohne jede Gewährleistung. Details stehen in [LICENSE](LICENSE).

Die Lizenzen der in `anvil.exe` enthaltenen Bibliotheken stehen in `THIRD-PARTY-LICENSES.txt` im Release-Archiv.

Apache, PHP, die Datenbanken und die übrigen Pakete sind nicht Teil von Anvil. Sie werden von den Herstellern heruntergeladen und
haben eigene Lizenzen. Anvil steht in keiner Verbindung zu diesen Projekten, ihre Namen sind Marken der jeweiligen Inhaber.
