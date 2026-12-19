// Detailed help for every page, opened via the "?" button next to the title (or F1).
// Text in `backticks` is shown as code. `en` must have the same pages as `de`.

export type HelpPageId = "services" | "projects" | "logs" | "apache" | "php" | "database" | "packages" | "settings";

export type HelpSection = {
  heading: string;
  /** Optional paragraph below the heading */
  text?: string;
  /** Term and explanation */
  items?: [string, string][];
};

export type HelpPage = {
  intro: string;
  sections: HelpSection[];
};

type HelpDict = Record<HelpPageId, HelpPage>;

const de: HelpDict = {
  services: {
    intro:
      "Hier startest und stoppst du die Server, aus denen deine Entwicklungsumgebung besteht. Jede Zeile steht für einen Dienst.",
    sections: [
      {
        heading: "Alle Dienste",
        items: [
          ["Statuszeile", "Unter dem Titel steht, wie viele der installierten Dienste gerade laufen."],
          [
            "Alle starten / Alle stoppen",
            "Startet alle installierten Dienste in der richtigen Reihenfolge oder stoppt sie wieder. Kürzel: `Strg+Umschalt+S`. Dieselbe Funktion bietet das Anvil-Symbol im Infobereich.",
          ],
          [
            "Server und Werkzeuge",
            "Oben stehen die Server mit eigenem Prozess und Port, darunter die Werkzeuge (phpMyAdmin, Adminer), die in Apache laufen. Angezeigt werden nur installierte Dienste; nicht installierte stehen am Seitenende mit einem Link zu den Paketen.",
          ],
          [
            "Ausblenden",
            "Das Augen-Symbol rechts blendet einen Dienst auf dieser Seite aus; er funktioniert weiter wie gewohnt und wird auch von „Alle starten“ erfasst. Mit dem Schalter „Ausgeblendete anzeigen“ holst du ihn zurück und kannst ihn wieder einblenden.",
          ],
        ],
      },
      {
        heading: "Ein Dienst",
        items: [
          [
            "Linke Kante",
            "Kalt = gestoppt, wandernde Glut = startet oder stoppt, glühend = läuft (mit Laufzeit), rot = Fehler. Bei einem Fehler steht die Meldung direkt darunter.",
          ],
          [
            "Version",
            "Welche der installierten Versionen benutzt wird. Läuft der Dienst, wird er nach dem Wechsel sofort neu gestartet. Weitere Versionen installierst du unter Pakete.",
          ],
          [
            "PHP (bei Apache)",
            "Die PHP-Version, mit der Apache deine Seiten ausführt. Auch hier startet ein laufender Apache nach dem Wechsel neu.",
          ],
          [
            "MariaDB und MySQL",
            "Zwei eigenständige Dienste, beide standardmäßig auf Port 3306, dem Port, den Projekte erwarten. Darum kann nur einer gleichzeitig laufen: Läuft der eine, weist der andere vor dem Start darauf hin und bietet beim Start einen freien Port an. Sollen beide parallel laufen, braucht einer von ihnen einen anderen Port. Die Daten liegen getrennt.",
          ],
          [
            "Ports",
            "Auf welchem Port der Dienst lauscht, z. B. 80 für Apache, 443 für HTTPS, 3306 für die Datenbank. Der Port lässt sich nur bei gestopptem Dienst ändern.",
          ],
          [
            "Port belegt",
            "Ist ein Port schon von einem anderen Programm belegt, schlägt der Start fehl. Anvil sucht dann einen freien Port und bietet „Port … verwenden und starten“ an.",
          ],
        ],
      },
      {
        heading: "Knöpfe",
        items: [
          ["Starten / Stoppen", "Schaltet den einzelnen Dienst ein oder aus."],
          ["Neu starten", "Nur bei laufenden Diensten. Nötig, damit geänderte Einstellungen greifen."],
          ["Log", "Springt zu den Logs und zeigt die passende Logdatei des Dienstes."],
          ["Im Browser öffnen", "Bei laufendem Apache: öffnet http://localhost mit der Anvil-Startseite."],
          ["Posteingang", "Bei laufendem Mailpit: zeigt alle abgefangenen E-Mails im Browser."],
          ["Installieren", "Erscheint bei fehlenden Diensten und führt zu den Paketen."],
        ],
      },
      {
        heading: "phpMyAdmin",
        text: "phpMyAdmin ist kein eigener Dienst, sondern läuft in Apache unter `/phpmyadmin` und meldet sich automatisch als root an. Es ist bereit, sobald Apache und die Datenbank laufen. Die Zeile zeigt, worauf noch gewartet wird, und bietet bei Bedarf einen Neustart von Apache an.",
      },
      {
        heading: "PostgreSQL",
        text: "PostgreSQL läuft unabhängig von MariaDB oder MySQL auf eigenem Port (Standard 5432), beide können gleichzeitig laufen. Beim ersten Start legt Anvil `data/postgresql-<Hauptversion>/` an, mit dem Benutzer `postgres` ohne Passwort, nur von diesem Rechner aus erreichbar. Im Terminal sind `psql`, `pg_dump` und die übrigen Client-Programme bereits für diesen Server konfiguriert.",
      },
      {
        heading: "Adminer",
        text: "Adminer läuft wie phpMyAdmin in Apache, unter `/adminer`, und kann MariaDB, MySQL und PostgreSQL verwalten. Für jede laufende Datenbank gibt es eine Schaltfläche, die ohne Passwort direkt anmeldet. Für PostgreSQL braucht PHP die Extensions `pgsql` und `pdo_pgsql`.",
      },
      {
        heading: "Mailpit",
        text: "Mailpit fängt alle E-Mails ab, die PHP verschickt (z. B. mit `mail()`), und stellt sie im Posteingang dar. Keine E-Mail verlässt deinen Rechner. PHP ist automatisch auf den SMTP-Port von Mailpit eingestellt.",
      },
      {
        heading: "Hinweise oben",
        items: [
          [
            "Visual C++ Runtime",
            "Apache und PHP brauchen die Microsoft Visual C++ Runtime. Fehlt sie oder ist sie zu alt, kannst du sie hier mit einem Klick installieren.",
          ],
          ["Updates", "Gibt es neuere Versionen deiner installierten Pakete, erscheint ein Hinweis mit Link zu den Paketen."],
        ],
      },
      {
        heading: "Überall verfügbar",
        items: [
          ["Strg+1 … Strg+8", "Wechselt direkt zu Dienste, Projekte, Logs, Apache, PHP, Datenbanken, Pakete und Einstellungen."],
          ["F1", "Öffnet diese Hilfe für die aktuelle Seite."],
          [
            "Ordner in der Seitenleiste",
            "Terminal öffnet eine Konsole in `www/` mit PHP, Composer und Datenbank-Client im PATH. Dazu die Ordner `www/` (deine Projekte), `bin/` (installierte Programme), Vorlagen und der Hauptordner von Anvil.",
          ],
          ["ZIP ins Fenster ziehen", "Installiert Apache, PHP, MariaDB, MySQL, phpMyAdmin oder Mailpit aus einer heruntergeladenen ZIP-Datei."],
        ],
      },
    ],
  },

  projects: {
    intro:
      "Jeder Ordner in `www/` ist ein eigenes Projekt und unter einer eigenen Adresse erreichbar: Der Ordner `shop` wird zu http://shop.localhost. Einträge in der hosts-Datei sind dafür nicht nötig.",
    sections: [
      {
        heading: "Neues Projekt",
        items: [
          [
            "Name",
            "Erlaubt sind Buchstaben, Ziffern und Bindestriche, nicht am Anfang oder Ende. Der Name wird Teil der Adresse, also z. B. `mein-shop.localhost`.",
          ],
          ["Anlegen", "Erstellt `www/name/` mit einer kleinen `index.php`, die PHP-Version und Uhrzeit zeigt."],
          [
            "Eigene Ordner",
            "Du kannst Ordner auch direkt im Explorer anlegen, kopieren oder per Git klonen. Die Liste aktualisiert sich, sobald du zu Anvil zurückkehrst.",
          ],
        ],
      },
      {
        heading: "Projektliste",
        items: [
          ["Adresse", "Klick auf die Adresse öffnet das Projekt im Browser. Mit HTTPS gibt es zusätzlich einen https-Link."],
          [
            "Kein gültiger Hostname",
            "Enthält der Ordnername z. B. Leerzeichen oder Unterstriche, ist er nur unter `localhost/ordnername` erreichbar. Benenne den Ordner um, um eine eigene Adresse zu bekommen.",
          ],
          ["Keine index.php", "Im Ordner liegt keine Startseite. Je nach Apache-Einstellung erscheint dann eine Dateiliste oder ein Fehler."],
          ["Zeitangabe", "Wann im Projektordner zuletzt etwas geändert wurde."],
          ["Ordner", "Öffnet das Projekt im Explorer."],
          ["Terminal", "Öffnet eine Konsole direkt im Projektordner, mit PHP, Composer und Datenbank-Client im PATH."],
          ["Dateien", "Öffnet den Dateibrowser mit eingebautem Editor für dieses Projekt."],
          ["Öffnen", "Öffnet das Projekt im Browser. Setzt einen laufenden Apache voraus."],
        ],
      },
      {
        heading: "Dateien und Editor",
        text: "Für schnelle Änderungen an `.htaccess`, `.env` oder einer PHP-Datei, ohne eine IDE zu starten. Geöffnete Dateien bleiben offen, auch wenn du die Seite wechselst.",
        items: [
          ["Dateiliste", "Ordner öffnen sich per Klick. `node_modules`, `vendor` und `.git` sind blasser dargestellt. Neue Dateien und Ordner werden im ausgewählten Ordner angelegt. `F2` benennt um, `Entf` verschiebt in den Papierkorb (Bestätigung durch einen zweiten Klick)."],
          ["Speichern", "`Strg+S` speichert. Ein glühender Punkt im Tab zeigt ungespeicherte Änderungen. `Strg+W` schließt den Tab, `Strg+Tab` wechselt zwischen den Tabs."],
          ["Suchen", "`Strg+F` sucht in der Datei, mit Ersetzen und regulären Ausdrücken."],
          ["Format der Datei", "Zeilenenden (CRLF oder LF), BOM und Kodierung bleiben beim Speichern erhalten. Unten rechts steht, was die Datei verwendet. Dateien ab 2 MB und Binärdateien öffnet der Editor nicht."],
          ["Änderungen von außen", "Ändert ein anderes Programm eine geöffnete Datei, lädt Anvil sie neu. Hast du selbst ungespeicherte Änderungen, fragt Anvil, welche Version gelten soll."],
          ["VS Code", "Ist Visual Studio Code installiert, öffnet die Schaltfläche das Projekt dort, mit der aktuellen Datei."],
        ],
      },
      {
        heading: "Oben rechts",
        items: [
          ["Terminal", "Konsole im Ordner `www/`."],
          ["www", "Öffnet den Ordner `www/` im Explorer."],
        ],
      },
      {
        heading: "Hinweise",
        items: [
          ["Apache läuft nicht", "Ohne Apache sind die Projekte nicht erreichbar. Die Schaltfläche startet ihn direkt."],
          [
            "HTTPS-Zertifikat",
            "Jedes Projekt braucht einen Eintrag im Zertifikat. Neue Projekte bekommen ihn beim nächsten Start von Apache, bis dahin zeigt der Browser eine Warnung.",
          ],
          ["Composer", "Zeigt, ob Composer installiert ist. Er steht in jedem Anvil-Terminal als `composer` bereit."],
        ],
      },
    ],
  },

  logs: {
    intro:
      "Hier siehst du alle Logdateien aus dem Ordner `logs/`. Die Anzeige aktualisiert sich live, während die Dienste schreiben.",
    sections: [
      {
        heading: "Dateiliste links",
        text: "Die Logs sind nach Dienst gruppiert, daneben steht die Dateigröße. Leere Dateien sind blasser dargestellt. Ein Tooltip beschreibt den Inhalt jeder Datei.",
        items: [
          ["Fehler", "Warnungen und Fehler des Dienstes. Die erste Anlaufstelle bei Problemen."],
          ["Zugriffe", "Jede Anfrage an Apache. Lässt sich unter Apache abschalten."],
          ["Startausgabe", "Ausgabe des Prozesses während des Starts. Aufschlussreich, wenn ein Dienst gar nicht erst startet."],
          ["Server-Log", "Start, Stopp und Fehler der Datenbank."],
          ["Weitere", "Sonstige Logs, z. B. das Xdebug-Log."],
        ],
      },
      {
        heading: "Werkzeuge",
        items: [
          ["Filtern", "Zeigt nur Zeilen, die den eingegebenen Text enthalten."],
          [
            "Mitlaufen (Pfeil nach unten)",
            "Hält die Anzeige am Ende, sodass neue Zeilen sofort sichtbar sind. Scrollst du nach oben, pausiert das Mitlaufen automatisch.",
          ],
          ["Zeilenumbruch", "Bricht lange Zeilen um, statt seitlich zu scrollen."],
          [
            "Log leeren (Papierkorb)",
            "Leert die Datei. Zur Bestätigung ist ein zweiter Klick nötig. Der Vorgang lässt sich nicht rückgängig machen.",
          ],
          ["Im Editor öffnen", "Öffnet die Datei im Windows Editor."],
          ["Ordner", "Öffnet den Ordner `logs/` im Explorer."],
        ],
      },
      {
        heading: "Farben",
        text: "Zeilen mit Fehlern sind rot, Warnungen gelb hervorgehoben, damit du Probleme beim Durchscrollen schnell findest.",
      },
    ],
  },

  apache: {
    intro:
      "Hier stellst du Apache ein: die wichtigsten Werte aus der httpd.conf und welche Module geladen werden. Die Einstellungen gelten für alle installierten Apache-Versionen und werden in `anvil.json` gespeichert.",
    sections: [
      {
        heading: "Wie Änderungen wirken",
        text: "Anvil schreibt die httpd.conf bei jedem Start von Apache neu. Änderungen werden sofort gespeichert, greifen aber erst nach einem Neustart. Läuft Apache noch mit der alten Konfiguration, erscheint oben ein Hinweis mit einer Schaltfläche zum Neustart.",
      },
      {
        heading: "Oben rechts",
        items: [
          ["httpd.conf ansehen", "Öffnet die zuletzt erzeugte httpd.conf im Editor. Nur zur Ansicht: Manuelle Änderungen werden beim nächsten Start überschrieben."],
          ["Version", "Wechselt die Apache-Version. Ein laufender Apache startet danach neu."],
        ],
      },
      {
        heading: "httpd.conf",
        items: [
          [
            "Log-Level",
            "Wie ausführlich Apache ins Fehlerlog schreibt. `warn` genügt für den normalen Betrieb. Zur Analyse von mod_rewrite-Problemen eignen sich `debug` oder `trace1`, beide erzeugen jedoch sehr viele Einträge.",
          ],
          [
            "Startseiten",
            "Dateinamen, die beim Aufruf eines Ordners gesucht werden, in dieser Reihenfolge, getrennt durch Leerzeichen, z. B. `index.php index.html`.",
          ],
          ["Timeout (s)", "Wie viele Sekunden Apache auf langsame Clients und Backends wartet, bevor die Verbindung abbricht."],
          ["Threads", "Wie viele Verbindungen Apache gleichzeitig bearbeitet (ThreadsPerChild)."],
          ["Ordnerinhalt anzeigen", "Ordner ohne Startseite zeigen eine Dateiliste statt eines Fehlers."],
          ["Zugriffslog", "Schreibt jede Anfrage nach `logs/apache_access.log`. Deaktivieren spart Speicherplatz."],
          ["Standardwerte", "Setzt alle Werte dieses Abschnitts auf die Anvil-Standards zurück. Die Module bleiben unverändert."],
        ],
      },
      {
        heading: "Module",
        text: "Die Liste zeigt alle Module der gewählten Apache-Version. Unter „Häufig verwendet“ stehen die Standardauswahl und bekannte Module mit Beschreibung, der Rest unter „Weitere“. Mit dem Filterfeld suchst du nach Namen.",
        items: [
          ["Häkchen", "Lädt das Modul beim nächsten Start oder lässt es weg."],
          ["Standard", "Gehört zur Anvil-Standardauswahl."],
          ["fest", "Wird von Anvil selbst benötigt oder ist in deiner eigenen Vorlage fest eingetragen und lässt sich hier nicht abwählen."],
          ["automatisch", "Nicht ausgewählt, wird aber geladen, weil ein anderes Modul es benötigt."],
          ["Standardauswahl", "Setzt die Auswahl auf die Anvil-Standards zurück."],
        ],
      },
      {
        heading: "Eigene Vorlage",
        text: "Für Einstellungen, die es hier nicht gibt, kopierst du `templates/_standard/httpd.conf.tpl` nach `templates/` und passt sie an. Anvil nutzt dann deine Vorlage. Fehlen darin Platzhalter, erscheint ein Hinweis, welche Werte nur angehängt werden können.",
      },
    ],
  },

  php: {
    intro:
      "Hier stellst du PHP ein: Xdebug, die wichtigsten php.ini-Werte und welche Extensions aktiv sind. Die Einstellungen gelten für alle installierten PHP-Versionen und werden in `anvil.json` gespeichert.",
    sections: [
      {
        heading: "Wie Änderungen wirken",
        text: "PHP läuft innerhalb von Apache. Anvil schreibt die php.ini bei jedem Start von Apache neu, Änderungen greifen also nach einem Neustart von Apache. Bis dahin erscheint oben ein Hinweis mit einer Schaltfläche zum Neustart.",
      },
      {
        heading: "Oben rechts",
        items: [
          ["php.ini ansehen", "Öffnet die zuletzt erzeugte php.ini im Editor. Nur zur Ansicht: Manuelle Änderungen werden beim nächsten Start überschrieben."],
          ["Version", "Wechselt die PHP-Version, die Apache nutzt. Ein laufender Apache startet danach neu."],
        ],
      },
      {
        heading: "Xdebug",
        text: "Xdebug ist ein Debugger für PHP. Fehlt er für die gewählte PHP-Version, lädt Anvil ihn passend von xdebug.org herunter.",
        items: [
          ["Schalter", "Schaltet Xdebug ein oder aus. Ohne Xdebug arbeitet PHP deutlich schneller."],
          ["Xdebug-Log", "Zeigt das Log von Xdebug, hilfreich, wenn die IDE keine Verbindung herstellen kann."],
          ["Neu laden", "Lädt Xdebug erneut herunter, z. B. nach einem PHP-Update."],
          [
            "Modi",
            "`develop` erweitert var_dump- und Fehlerausgaben, `debug` erlaubt schrittweises Debuggen mit der IDE, `coverage` liefert Code-Coverage für PHPUnit, `profile` schreibt Profiler-Dateien nach `tmp/xdebug`, `trace` protokolliert Funktionsaufrufe.",
          ],
          [
            "Starten: Mit Trigger",
            "Xdebug wird nur aktiv, wenn die Anfrage das Cookie oder den Parameter `XDEBUG_TRIGGER` mitbringt, z. B. über eine Browser-Erweiterung. Empfohlen.",
          ],
          ["Starten: Immer", "Xdebug ist bei jeder Anfrage aktiv. Ohne empfangsbereite IDE verzögert sich jede Anfrage geringfügig."],
          ["IDE-Host und IDE-Port", "Wohin Xdebug sich verbindet. Normalerweise `127.0.0.1` und Port `9003`, wie in PhpStorm oder VS Code eingestellt."],
          ["IDE-Key", "Optional. Nur nötig, wenn deine IDE einen bestimmten Schlüssel erwartet."],
          ["Standardwerte", "Setzt Modi, Startverhalten, IDE-Host, IDE-Port und IDE-Key auf die Anvil-Standards zurück. Ob Xdebug an oder aus ist, bleibt unverändert."],
        ],
      },
      {
        heading: "php.ini",
        items: [
          ["Speicherlimit", "Wie viel Arbeitsspeicher ein Skript höchstens belegen darf, z. B. `256M`, `2G` oder `-1` für unbegrenzt."],
          ["Max. Upload", "Größte Datei, die hochgeladen werden darf."],
          ["Max. POST-Größe", "Größte Anfrage insgesamt. Sollte mindestens so groß sein wie Max. Upload, sonst scheitern große Uploads."],
          [
            "Max. Laufzeit (s)",
            "Nach wie vielen Sekunden ein Skript abgebrochen wird, `0` = unbegrenzt. Mit Xdebug im Modus debug gilt automatisch kein Limit, damit eine Sitzung am Haltepunkt nicht abbricht.",
          ],
          ["Zeitzone", "Standard-Zeitzone für Datumsfunktionen, z. B. `Europe/Berlin`."],
          ["Fehler anzeigen", "Gibt PHP-Fehler direkt auf der Seite aus. Für die Entwicklung empfohlen."],
          ["Opcache", "Speichert kompilierten Code zwischen. Anvil prüft dabei bei jeder Anfrage auf geänderte Dateien, Änderungen am Code wirken also sofort."],
          ["Standardwerte", "Setzt alle php.ini-Werte dieses Abschnitts auf die Anvil-Standards zurück."],
        ],
      },
      {
        heading: "Extensions",
        text: "Die Liste zeigt alle Extensions der gewählten PHP-Version. Unter „Häufig verwendet“ stehen die Standardauswahl und bekannte Extensions mit Beschreibung, der Rest unter „Weitere“. Mit dem Filterfeld suchst du nach Namen.",
        items: [
          ["Häkchen", "Aktiviert die Extension beim nächsten Start von Apache oder lässt sie weg."],
          ["Standard", "Gehört zur Anvil-Standardauswahl."],
          ["Standardauswahl", "Setzt die Auswahl auf die Anvil-Standards zurück."],
        ],
      },
      {
        heading: "Eigene Vorlage",
        text: "Für Werte, die es hier nicht gibt, kopierst du `templates/_standard/php.ini.tpl` nach `templates/` und passt sie an. Anvil nutzt dann deine Vorlage.",
      },
    ],
  },

  database: {
    intro:
      "Hier stellst du die Datenbankserver ein: MariaDB bzw. MySQL über die my.ini, PostgreSQL über seine Startparameter. Die Seite zeigt nur Abschnitte für installierte Datenbanken. Die Werte gelten für alle Versionen und werden in `anvil.json` gespeichert. Darunter verwaltest du die Datenordner in `data/`.",
    sections: [
      {
        heading: "Wie Änderungen wirken",
        text: "Anvil schreibt die my.ini und die PostgreSQL-Parameter bei jedem Start der Datenbank neu. Änderungen werden sofort gespeichert, greifen aber erst nach einem Neustart. Läuft eine Datenbank noch mit der alten Konfiguration, erscheint oben ein Hinweis mit einer Schaltfläche zum Neustart. Deine Daten bleiben dabei unverändert.",
      },
      {
        heading: "MariaDB / MySQL",
        text: "Beide nutzen dieselbe Vorlage, die Werte gelten also für beide. „my.ini ansehen“ öffnet die zuletzt erzeugte Datei im Editor.",
        items: [
          ["Buffer Pool (MB)", "Arbeitsspeicher, in dem InnoDB Tabellen und Indizes hält. Mehr Speicher beschleunigt große Datenbanken, 256 MB reichen für die meisten Projekte."],
          ["Max. Paket (MB)", "Größte einzelne Abfrage oder Zeile. Bei Fehlern wie „MySQL server has gone away“ während großer Importe hilft ein höherer Wert."],
          ["Max. Verbindungen", "Wie viele Verbindungen gleichzeitig offen sein dürfen."],
          ["SQL-Modus", "„Standard“ setzt keinen `sql_mode`, es gilt die Vorgabe der installierten Version. „Streng“ setzt `STRICT_TRANS_TABLES`, `NO_ZERO_DATE`, `NO_ZERO_IN_DATE` und `ERROR_FOR_DIVISION_BY_ZERO`: Ungültige Werte und Nulldaten lösen Fehler aus, wie es moderne Frameworks erwarten. `ONLY_FULL_GROUP_BY` bleibt dabei deaktiviert. „Tolerant“ setzt nur `NO_ENGINE_SUBSTITUTION`: Ungültige Werte werden mit einer Warnung angepasst, was ältere Anwendungen häufig voraussetzen."],
          ["Langsame Abfragen loggen", "Schreibt Abfragen, die länger als der Schwellwert dauern, nach `logs/mariadb_slow.log` bzw. `logs/mysql_slow.log`."],
          ["Alle Abfragen loggen", "Schreibt jede Abfrage nach `logs/mariadb_query.log` bzw. `logs/mysql_query.log`. Nützlich zur Fehlersuche, die Datei wächst jedoch schnell."],
        ],
      },
      {
        heading: "PostgreSQL",
        text: "Die Werte werden beim Start als `-c`-Parameter übergeben und überschreiben die postgresql.conf im Datenordner. „Parameter ansehen“ zeigt, womit PostgreSQL zuletzt gestartet wurde.",
        items: [
          ["Shared Buffers (MB)", "Gemeinsamer Cache für Tabellen und Indizes."],
          ["Work Mem (MB)", "Speicher pro Sortierung oder Hash-Operation. Eine Abfrage kann ihn mehrfach belegen, daher den Wert nicht zu hoch wählen."],
          ["Max. Verbindungen", "Wie viele Verbindungen gleichzeitig offen sein dürfen."],
          ["Abfragen loggen", "`ddl` loggt Schemaänderungen, `mod` zusätzlich alle Datenänderungen, `all` jede Abfrage."],
          ["Langsame Abfragen loggen", "Loggt Abfragen über dem Schwellwert in Millisekunden mit ihrer Dauer. Mit `0` wird jede Abfrage mit Dauer geloggt."],
          ["Logdatei", "Alle Meldungen des Servers, einschließlich der Abfrage-Logs, werden in `logs/postgresql.log` geschrieben."],
        ],
      },
      {
        heading: "Datenbank-Daten",
        text: "Jede Versionsreihe von MariaDB, MySQL und PostgreSQL (z. B. MariaDB 11.4 oder PostgreSQL 18) hat einen eigenen Ordner in `data/`. Die Liste zeigt Größe, welche installierten Versionen ihn nutzen und ob er gerade in Benutzung ist. Sie erscheint auch, wenn keine Datenbank mehr installiert ist, aber noch Daten vorhanden sind.",
        items: [
          [
            "Löschen",
            "Verschiebt den Ordner mit allen Datenbanken in den Papierkorb. Zur Bestätigung ist ein zweiter Klick nötig. Beim nächsten Start wird eine leere Datenbank angelegt.",
          ],
          ["Downgrade", "Innerhalb einer Reihe ist ein Downgrade nur mit neu angelegten Daten möglich: Ordner löschen und die ältere Version starten."],
          ["Keine passende Version installiert", "Die Daten gehören zu einer Version, die nicht mehr installiert ist."],
        ],
      },
      {
        heading: "Eigene Vorlage",
        text: "Für weitere MariaDB/MySQL-Einstellungen kopierst du `templates/_standard/my.ini.tpl` nach `templates/` und passt sie an. Behalte den Platzhalter `{{DB_SETTINGS}}`, sonst hängt Anvil die Werte dieser Seite in einem eigenen [mysqld]-Abschnitt ans Ende an.",
      },
    ],
  },

  packages: {
    intro:
      "Hier installierst und entfernst du Versionen von Apache, PHP, MariaDB, MySQL, PostgreSQL, phpMyAdmin, Adminer, Mailpit, Composer und Node.js. Mehrere Versionen können nebeneinander installiert sein, welche benutzt wird, wählst du unter Dienste.",
    sections: [
      {
        heading: "Installieren",
        items: [
          ["Installieren", "Lädt die Version herunter, prüft die Prüfsumme und entpackt sie nach `bin/`. Der Fortschritt wird in der Zeile angezeigt."],
          [
            "ZIP-Datei",
            "Alternativ eine heruntergeladene ZIP-Datei ins Fenster ziehen oder in den Ordner `install/` legen. Anvil erkennt Produkt und Version selbst. Die Installationen aus Dateien erscheinen oben in einer eigenen Liste.",
          ],
          ["Install-Ordner öffnen", "Öffnet `install/` im Explorer."],
          ["Erneut versuchen", "Erscheint, wenn eine Installation fehlgeschlagen ist. Die Ursache wird darunter angezeigt."],
        ],
      },
      {
        heading: "Versionsliste",
        items: [
          ["Eingeklappte Liste", "Zeigt die neueste Version, alles Installierte und verfügbare Updates. Bei PHP zusätzlich die neueste Version der drei jüngsten Zweige, z. B. 8.5, 8.4 und 8.3, da viele Projekte noch nicht auf dem neuesten Zweig laufen."],
          ["Weitere Versionen", "Klappt die vollständige Liste eines Produkts auf, mit Suchfeld."],
          ["Ältere Versionen", "Zeigt zusätzlich Versionen aus den Archiven der Anbieter."],
          ["aktuell", "Die neueste Version des Produkts."],
          ["Update", "Neuere Version im selben Zweig wie eine installierte, z. B. PHP 8.3.10 → 8.3.14."],
          ["veraltet", "Der Anbieter führt die Version nur noch im Archiv. Teilweise gibt es keine Prüfsumme, dann kann der Download nicht auf Beschädigung geprüft werden."],
          ["lokal", "Installiert, aber nicht im Online-Katalog, z. B. aus einer ZIP-Datei."],
          ["LTS und andere Etiketten", "Zusatzinfos des Anbieters, z. B. Langzeit-Support."],
        ],
      },
      {
        heading: "Entfernen",
        text: "„Entfernen“ löscht die Version aus `bin/`. Zur Bestätigung ist ein zweiter Klick nötig. Läuft die Version gerade, wird sie vorher gestoppt. Datenbank-Daten in `data/` bleiben dabei erhalten, löschen lassen sie sich unter Datenbanken.",
      },
      {
        heading: "Katalog",
        items: [
          ["Stand", "Wann die Versionsliste zuletzt abgerufen wurde. Sie wird lokal gespeichert und ist auch offline verfügbar."],
          ["Liste aktualisieren", "Fragt die Anbieter neu ab. Automatisch geschieht das beim Programmstart, sofern eine Internetverbindung besteht und der Offline-Modus aus ist."],
          ["Offline-Modus aktiv", "Anvil greift nicht auf das Internet zu. Die gespeicherte Liste bleibt sichtbar, Downloads sind abgeschaltet. ZIP-Dateien lassen sich weiterhin per Drag & Drop oder über den Install-Ordner installieren."],
          ["Nicht alle Quellen erreichbar", "Mindestens ein Anbieter hat nicht geantwortet. Die Versionen der übrigen Produkte sind weiterhin verfügbar."],
        ],
      },
      {
        heading: "Visual C++ Runtime",
        text: "Apache und PHP brauchen die Microsoft Visual C++ Runtime. Fehlt sie oder ist sie zu alt, erscheint oben ein Hinweis. Die Installation fragt einmalig nach Administratorrechten.",
      },
    ],
  },

  settings: {
    intro:
      "Allgemeine Einstellungen von Anvil. Alles wird in `anvil.json` im Anvil-Ordner gespeichert und bleibt erhalten, wenn du den Ordner kopierst oder auf einen USB-Stick verschiebst.",
    sections: [
      {
        heading: "Darstellung und Sprache",
        items: [
          ["Darstellung", "Helles oder dunkles Farbschema. System folgt der Windows-Einstellung."],
          ["Sprache", "Deutsch oder Englisch. System folgt der Windows-Sprache."],
        ],
      },
      {
        heading: "Programmstart",
        items: [
          [
            "Im Infobereich weiterlaufen",
            "Beim Schließen des Fensters laufen Anvil und die Dienste im Infobereich neben der Uhr weiter. Beenden über das Anvil-Symbol dort.",
          ],
          ["Dienste beim Start starten", "Startet alle installierten Dienste, sobald Anvil geöffnet wird."],
          ["Mit Windows starten", "Anvil startet bei der Anmeldung unsichtbar im Infobereich."],
        ],
      },
      {
        heading: "HTTPS",
        text: "Macht https://localhost und https://name.localhost verfügbar. Anvil erstellt dafür ein eigenes Zertifikat. Die Einstellung greift beim nächsten Start von Apache, den HTTPS-Port stellst du unter Dienste ein.",
        items: [
          [
            "Zertifikat vertrauen",
            "Damit Browser keine Warnung zeigen, muss Windows dem Anvil-Zertifikat vertrauen. Windows fragt einmalig nach einer Bestätigung. Administratorrechte sind nicht erforderlich, die Einstellung gilt nur für dein Benutzerkonto.",
          ],
          ["Vertrauen entziehen", "Entfernt das Zertifikat wieder aus dem Windows-Zertifikatspeicher."],
          ["Firefox", "Firefox nutzt einen eigenen Speicher. Bleibt die Warnung, in `about:config` den Wert `security.enterprise_roots.enabled` auf `true` setzen."],
        ],
      },
      {
        heading: "Internet",
        items: [
          ["Online", "Beim Start prüft Anvil, ob eine Internetverbindung besteht, aktualisiert dann die Paketliste und meldet neuere Versionen im selben Zweig, z. B. PHP 8.3.10 → 8.3.14. Ohne Verbindung wird die gespeicherte Liste verwendet."],
          ["Offline-Modus", "Anvil greift nie auf das Internet zu: keine Paket-Downloads, keine Aktualisierung der Paketliste, kein Xdebug- oder Runtime-Download."],
          ["Jetzt prüfen", "Sucht sofort nach Updates."],
        ],
      },
    ],
  },
};

const en: HelpDict = {
  services: {
    intro:
      "This is where you start and stop the servers that make up your development environment. Each row is one service.",
    sections: [
      {
        heading: "All services",
        items: [
          ["Status line", "Below the title you see how many of the installed services are running."],
          [
            "Start all / Stop all",
            "Starts all installed services in the right order or stops them again. Shortcut: `Ctrl+Shift+S`. The Anvil icon in the notification area offers the same function.",
          ],
          [
            "Servers and tools",
            "Servers with their own process and port come first, below them the tools (phpMyAdmin, Adminer) that run inside Apache. Only installed services are shown; services that are not installed are listed at the bottom with a link to the packages.",
          ],
          [
            "Hiding",
            "The eye icon on the right hides a service on this page; it keeps working as usual and is still included in “Start all”. The “Show hidden” switch brings it back so you can unhide it.",
          ],
        ],
      },
      {
        heading: "A service",
        items: [
          [
            "Left edge",
            "Cold = stopped, moving embers = starting or stopping, glowing = running (with uptime), red = error. On an error the message appears right below.",
          ],
          [
            "Version",
            "Which of the installed versions is used. A running service restarts right after switching. Install more versions under Packages.",
          ],
          ["PHP (on Apache)", "The PHP version Apache runs your sites with. A running Apache restarts after switching."],
          [
            "MariaDB and MySQL",
            "Two independent services, both on port 3306 by default, the port projects expect. So only one can run at a time: while one runs, the other points this out before starting and offers a free port when started. To run both in parallel, one of them needs a different port. Their data is kept separately.",
          ],
          [
            "Ports",
            "The port the service listens on, e.g. 80 for Apache, 443 for HTTPS, 3306 for the database. Can only be changed while the service is stopped.",
          ],
          [
            "Port in use",
            "If another program already uses a port, the start fails. Anvil then looks for a free port and offers “Use port … and start”.",
          ],
        ],
      },
      {
        heading: "Buttons",
        items: [
          ["Start / Stop", "Turns the individual service on or off."],
          ["Restart", "Only for running services. Needed for changed settings to take effect."],
          ["Log", "Jumps to Logs and shows the matching log file of the service."],
          ["Open in browser", "With Apache running: opens http://localhost with the Anvil start page."],
          ["Inbox", "With Mailpit running: shows all caught emails in the browser."],
          ["Install", "Shown for missing services and leads to Packages."],
        ],
      },
      {
        heading: "phpMyAdmin",
        text: "phpMyAdmin is not a service of its own but runs inside Apache at `/phpmyadmin` and logs in automatically as root. It is ready as soon as Apache and the database are running. The row shows what it is still waiting for and offers an Apache restart if needed.",
      },
      {
        heading: "PostgreSQL",
        text: "PostgreSQL runs independently of MariaDB or MySQL on its own port (5432 by default); both can run at the same time. On the first start Anvil creates `data/postgresql-<major version>/` with the user `postgres` and no password, reachable only from this computer. In the terminal, `psql`, `pg_dump` and the other client programs are already configured for this server.",
      },
      {
        heading: "Adminer",
        text: "Like phpMyAdmin, Adminer runs inside Apache, at `/adminer`, and manages MariaDB, MySQL and PostgreSQL. Each running database gets a button that logs in right away without a password. For PostgreSQL, PHP needs the `pgsql` and `pdo_pgsql` extensions.",
      },
      {
        heading: "Mailpit",
        text: "Mailpit catches all emails sent by PHP (e.g. with `mail()`) and shows them in its inbox. No email leaves your computer. PHP is automatically set to Mailpit's SMTP port.",
      },
      {
        heading: "Notices at the top",
        items: [
          [
            "Visual C++ Runtime",
            "Apache and PHP need the Microsoft Visual C++ Runtime. If it is missing or too old, you can install it here with one click.",
          ],
          ["Updates", "If newer versions of your installed packages exist, a notice links to Packages."],
        ],
      },
      {
        heading: "Available everywhere",
        items: [
          ["Ctrl+1 … Ctrl+8", "Jumps directly to Services, Projects, Logs, Apache, PHP, Databases, Packages and Settings."],
          ["F1", "Opens this help for the current page."],
          [
            "Folders in the sidebar",
            "Terminal opens a console in `www/` with PHP, Composer and the database client on the PATH. Plus the folders `www/` (your projects), `bin/` (installed programs), templates and the Anvil main folder.",
          ],
          ["Drag a ZIP into the window", "Installs Apache, PHP, MariaDB, MySQL, phpMyAdmin or Mailpit from a downloaded ZIP file."],
        ],
      },
    ],
  },

  projects: {
    intro:
      "Every folder in `www/` is a project of its own with its own address: the folder `shop` becomes http://shop.localhost. No hosts file entries are needed.",
    sections: [
      {
        heading: "New project",
        items: [
          [
            "Name",
            "Letters, digits and hyphens are allowed, not at the start or end. The name becomes part of the address, e.g. `my-shop.localhost`.",
          ],
          ["Create", "Creates `www/name/` with a small `index.php` that shows the PHP version and time."],
          [
            "Your own folders",
            "You can also create, copy or git-clone folders directly in Explorer. The list refreshes as soon as you return to Anvil.",
          ],
        ],
      },
      {
        heading: "Project list",
        items: [
          ["Address", "Click the address to open the project in the browser. With HTTPS there is an extra https link."],
          [
            "Not a valid host name",
            "If the folder name contains e.g. spaces or underscores, it is only reachable at `localhost/foldername`. Rename the folder to get its own address.",
          ],
          ["No index.php", "The folder has no start page. Depending on the Apache settings you get a file list or an error."],
          ["Time", "When something in the project folder last changed."],
          ["Folder", "Opens the project in Explorer."],
          ["Terminal", "Opens a console right in the project folder, with PHP, Composer and the database client on the PATH."],
          ["Files", "Opens the file browser with the built-in editor for this project."],
          ["Open", "Opens the project in the browser. Requires a running Apache."],
        ],
      },
      {
        heading: "Files and editor",
        text: "For quick changes to `.htaccess`, `.env` or a PHP file without starting an IDE. Open files stay open when you switch pages.",
        items: [
          ["File list", "Folders open on click. `node_modules`, `vendor` and `.git` are dimmed. New files and folders are created in the selected folder. `F2` renames, `Del` moves to the recycle bin (confirm with a second click)."],
          ["Saving", "`Ctrl+S` saves. A glowing dot on the tab marks unsaved changes. `Ctrl+W` closes the tab, `Ctrl+Tab` switches between tabs."],
          ["Search", "`Ctrl+F` searches the file, with replace and regular expressions."],
          ["File format", "Line endings (CRLF or LF), BOM and encoding are kept when saving. The bottom right shows what the file uses. Files of 2 MB or more and binary files are not opened."],
          ["Outside changes", "If another program changes an open file, Anvil reloads it. If you have unsaved changes yourself, Anvil asks which version to keep."],
          ["VS Code", "If Visual Studio Code is installed, this button opens the project there, with the current file."],
        ],
      },
      {
        heading: "Top right",
        items: [
          ["Terminal", "Console in the `www/` folder."],
          ["www", "Opens the `www/` folder in Explorer."],
        ],
      },
      {
        heading: "Notices",
        items: [
          ["Apache is not running", "Without Apache the projects are not reachable. The button starts it directly."],
          [
            "HTTPS certificate",
            "Every project needs an entry in the certificate. New projects get it on the next Apache start, until then the browser shows a warning.",
          ],
          ["Composer", "Shows whether Composer is installed. It is available as `composer` in every Anvil terminal."],
        ],
      },
    ],
  },

  logs: {
    intro: "All log files from the `logs/` folder. The view updates live while the services write.",
    sections: [
      {
        heading: "File list on the left",
        text: "Logs are grouped by service, with the file size next to them. Empty files are shown faded. A tooltip describes the contents of each file.",
        items: [
          ["Errors", "Warnings and errors of the service. The first place to look when problems occur."],
          ["Requests", "Every request to Apache. Can be turned off under Apache."],
          ["Startup output", "Output of the process during startup. Useful when a service does not start at all."],
          ["Server log", "Startup, shutdown and errors of the database."],
          ["Other", "Other logs, e.g. the Xdebug log."],
        ],
      },
      {
        heading: "Tools",
        items: [
          ["Filter", "Only shows lines containing the entered text."],
          [
            "Follow (down arrow)",
            "Keeps the view at the end so new lines show up right away. Scrolling up pauses following automatically.",
          ],
          ["Line wrap", "Wraps long lines instead of scrolling sideways."],
          ["Clear log (bin)", "Empties the file. A second click is required to confirm. This cannot be undone."],
          ["Open in Notepad", "Opens the file in Windows Notepad."],
          ["Folder", "Opens the `logs/` folder in Explorer."],
        ],
      },
      {
        heading: "Colors",
        text: "Error lines are highlighted red and warnings yellow, so you spot problems quickly while scrolling.",
      },
    ],
  },

  apache: {
    intro:
      "Configure Apache here: the most important httpd.conf values and which modules are loaded. The settings apply to all installed Apache versions and are stored in `anvil.json`.",
    sections: [
      {
        heading: "How changes apply",
        text: "Anvil rewrites httpd.conf every time Apache starts. Changes are saved right away but take effect after a restart. If Apache still runs with the old configuration, a notice with a restart button appears at the top.",
      },
      {
        heading: "Top right",
        items: [
          ["View httpd.conf", "Opens the most recently generated httpd.conf in the editor. Read-only view: manual edits are overwritten on the next start."],
          ["Version", "Switches the Apache version. A running Apache restarts afterwards."],
        ],
      },
      {
        heading: "httpd.conf",
        items: [
          [
            "Log level",
            "How much detail Apache writes to the error log. `warn` is sufficient for normal operation. To analyze mod_rewrite problems, use `debug` or `trace1`; both produce a large number of entries.",
          ],
          ["Index files", "File names looked up when a folder is requested, in this order, separated by spaces, e.g. `index.php index.html`."],
          ["Timeout (s)", "How many seconds Apache waits for slow clients and backends before dropping the connection."],
          ["Threads", "How many connections Apache handles at once (ThreadsPerChild)."],
          ["Show folder contents", "Folders without an index file show a file list instead of an error."],
          ["Access log", "Writes every request to `logs/apache_access.log`. Disabling it saves disk space."],
          ["Defaults", "Resets all values in this section to the Anvil defaults. Modules stay as they are."],
        ],
      },
      {
        heading: "Modules",
        text: "The list shows all modules of the selected Apache version. “Commonly used” holds the default selection and well-known modules with a description, the rest is under “Other”. Use the filter field to search by name.",
        items: [
          ["Checkbox", "Loads the module on the next start or leaves it out."],
          ["Default", "Part of the Anvil default selection."],
          ["fixed", "Required by Anvil itself or hard-coded in your own template, so it cannot be deselected here."],
          ["automatic", "Not selected, but loaded because another module needs it."],
          ["Default selection", "Resets the selection to the Anvil defaults."],
        ],
      },
      {
        heading: "Your own template",
        text: "For settings not offered here, copy `templates/_standard/httpd.conf.tpl` to `templates/` and edit it. Anvil then uses your template. If placeholders are missing, a notice shows which values can only be appended.",
      },
    ],
  },

  php: {
    intro:
      "Configure PHP here: Xdebug, the most important php.ini values and which extensions are enabled. The settings apply to all installed PHP versions and are stored in `anvil.json`.",
    sections: [
      {
        heading: "How changes apply",
        text: "PHP runs inside Apache. Anvil rewrites php.ini every time Apache starts, so changes take effect after an Apache restart. Until then a notice with a restart button appears at the top.",
      },
      {
        heading: "Top right",
        items: [
          ["View php.ini", "Opens the most recently generated php.ini in the editor. Read-only view: manual edits are overwritten on the next start."],
          ["Version", "Switches the PHP version Apache uses. A running Apache restarts afterwards."],
        ],
      },
      {
        heading: "Xdebug",
        text: "Xdebug is a debugger for PHP. If it is missing for the selected PHP version, Anvil downloads the matching build from xdebug.org.",
        items: [
          ["Switch", "Turns Xdebug on or off. Without Xdebug, PHP runs noticeably faster."],
          ["Xdebug log", "Shows the Xdebug log, helpful when your IDE cannot establish a connection."],
          ["Download again", "Downloads Xdebug again, e.g. after a PHP update."],
          [
            "Modes",
            "`develop` extends var_dump and error output, `debug` enables step debugging with your IDE, `coverage` provides code coverage for PHPUnit, `profile` writes profiler files to `tmp/xdebug`, `trace` records function calls.",
          ],
          [
            "Start: On trigger",
            "Xdebug only activates when the request carries the `XDEBUG_TRIGGER` cookie or parameter, e.g. via a browser extension. Recommended.",
          ],
          ["Start: Always", "Xdebug is active on every request. Without a listening IDE, every request is slightly delayed."],
          ["IDE host and IDE port", "Where Xdebug connects to. Usually `127.0.0.1` and port `9003`, as set in PhpStorm or VS Code."],
          ["IDE key", "Optional. Only needed if your IDE expects a specific key."],
          ["Defaults", "Resets modes, start behavior, IDE host, IDE port and IDE key to the Anvil defaults. Whether Xdebug is on or off stays unchanged."],
        ],
      },
      {
        heading: "php.ini",
        items: [
          ["Memory limit", "The most memory a script may use, e.g. `256M`, `2G` or `-1` for unlimited."],
          ["Max. upload", "The largest file that may be uploaded."],
          ["Max. POST size", "The largest request overall. Should be at least as large as max. upload, otherwise large uploads fail."],
          [
            "Max. run time (s)",
            "After how many seconds a script is stopped, `0` = unlimited. With Xdebug in debug mode there is automatically no limit, so a session waiting at a breakpoint is not aborted.",
          ],
          ["Time zone", "Default time zone for date functions, e.g. `Europe/Berlin`."],
          ["Display errors", "Prints PHP errors directly on the page. Recommended during development."],
          ["Opcache", "Caches compiled code. Anvil checks for changed files on every request, so code changes take effect immediately."],
          ["Defaults", "Resets all php.ini values in this section to the Anvil defaults."],
        ],
      },
      {
        heading: "Extensions",
        text: "The list shows all extensions of the selected PHP version. “Commonly used” holds the default selection and well-known extensions with a description, the rest is under “Other”. Use the filter field to search by name.",
        items: [
          ["Checkbox", "Enables the extension on the next Apache start or leaves it out."],
          ["Default", "Part of the Anvil default selection."],
          ["Default selection", "Resets the selection to the Anvil defaults."],
        ],
      },
      {
        heading: "Your own template",
        text: "For values not offered here, copy `templates/_standard/php.ini.tpl` to `templates/` and edit it. Anvil then uses your template.",
      },
    ],
  },

  database: {
    intro:
      "Configure the database servers here: MariaDB or MySQL through my.ini, PostgreSQL through its start options. The page only shows sections for installed databases. The values apply to all versions and are stored in `anvil.json`. Below that you manage the data folders in `data/`.",
    sections: [
      {
        heading: "How changes apply",
        text: "Anvil rewrites my.ini and the PostgreSQL options every time the database starts. Changes are saved right away but take effect after a restart. If a database still runs with the old configuration, a notice with a restart button appears at the top. Your data stays untouched.",
      },
      {
        heading: "MariaDB / MySQL",
        text: "Both use the same template, so the values apply to both. “View my.ini” opens the last generated file in the editor.",
        items: [
          ["Buffer pool (MB)", "Memory InnoDB keeps tables and indexes in. More memory speeds up large databases; 256 MB is enough for most projects."],
          ["Max. packet (MB)", "Largest single query or row. Raise it if big imports fail with “MySQL server has gone away”."],
          ["Max. connections", "How many connections may be open at the same time."],
          ["SQL mode", "“Default” sets no `sql_mode`; the default of the installed version applies. “Strict” sets `STRICT_TRANS_TABLES`, `NO_ZERO_DATE`, `NO_ZERO_IN_DATE` and `ERROR_FOR_DIVISION_BY_ZERO`: invalid values and zero dates raise errors, as modern frameworks expect. `ONLY_FULL_GROUP_BY` stays disabled. “Relaxed” sets only `NO_ENGINE_SUBSTITUTION`: invalid values are adjusted with a warning, which older applications often rely on."],
          ["Log slow queries", "Writes queries that take longer than the threshold to `logs/mariadb_slow.log` or `logs/mysql_slow.log`."],
          ["Log all queries", "Writes every query to `logs/mariadb_query.log` or `logs/mysql_query.log`. Useful for troubleshooting, but the file grows quickly."],
        ],
      },
      {
        heading: "PostgreSQL",
        text: "The values are passed as `-c` options on start and override postgresql.conf in the data folder. “View options” shows what PostgreSQL was last started with.",
        items: [
          ["Shared buffers (MB)", "Shared cache for tables and indexes."],
          ["Work mem (MB)", "Memory per sort or hash operation. A query can use it several times, so do not set it too high."],
          ["Max. connections", "How many connections may be open at the same time."],
          ["Log queries", "`ddl` logs schema changes, `mod` also all data changes, `all` every query."],
          ["Log slow queries", "Logs queries above the threshold in milliseconds with their duration. `0` logs every query with its duration."],
          ["Log file", "All server messages, including query logging, are written to `logs/postgresql.log`."],
        ],
      },
      {
        heading: "Database data",
        text: "Each version series of MariaDB, MySQL and PostgreSQL (e.g. MariaDB 11.4 or PostgreSQL 18) has its own folder in `data/`. The list shows the size, which installed versions use it and whether it is in use right now. It also appears when no database is installed anymore but data is left over.",
        items: [
          [
            "Delete",
            "Moves the folder with all databases to the recycle bin. A second click is required to confirm. The next start creates an empty database.",
          ],
          ["Downgrade", "Within a series, a downgrade is only possible with newly created data: delete the folder and start the older version."],
          ["No matching version installed", "The data belongs to a version that is no longer installed."],
        ],
      },
      {
        heading: "Custom template",
        text: "For more MariaDB/MySQL settings, copy `templates/_standard/my.ini.tpl` to `templates/` and adjust it. Keep the `{{DB_SETTINGS}}` placeholder, otherwise Anvil appends this page's values in a [mysqld] section of their own at the end.",
      },
    ],
  },

  packages: {
    intro:
      "Install and remove versions of Apache, PHP, MariaDB, MySQL, PostgreSQL, phpMyAdmin, Adminer, Mailpit, Composer and Node.js here. Several versions can be installed side by side, you pick the one in use under Services.",
    sections: [
      {
        heading: "Installing",
        items: [
          ["Install", "Downloads the version, verifies the checksum and extracts it to `bin/`. Progress is displayed in the row."],
          [
            "ZIP file",
            "Alternatively drag a downloaded ZIP file into the window or put it in the `install/` folder. Anvil detects product and version itself. Installations from files appear in a list of their own at the top.",
          ],
          ["Open install folder", "Opens `install/` in Explorer."],
          ["Try again", "Shown when an installation failed. The reason is shown below."],
        ],
      },
      {
        heading: "Version list",
        items: [
          ["Collapsed list", "Shows the newest version, everything installed and available updates. For PHP also the newest version of the three latest branches, e.g. 8.5, 8.4 and 8.3, since many projects do not yet run on the newest branch."],
          ["More versions", "Expands the full list of a product, with a search field."],
          ["Older versions", "Also shows versions from the vendors' archives."],
          ["latest", "The newest version of the product."],
          ["update", "A newer version in the same branch as an installed one, e.g. PHP 8.3.10 → 8.3.14."],
          ["outdated", "The vendor only keeps this version in its archive. Sometimes there is no checksum, so the download cannot be verified."],
          ["local", "Installed but not in the online catalog, e.g. from a ZIP file."],
          ["LTS and other labels", "Extra information from the vendor, e.g. long-term support."],
        ],
      },
      {
        heading: "Removing",
        text: "“Remove” deletes the version from `bin/`. A second click is required to confirm. If the version is running, it is stopped first. Database data in `data/` is kept; you can delete it under Databases.",
      },
      {
        heading: "Catalog",
        items: [
          ["As of", "When the version list was last fetched. It is stored locally and available offline."],
          ["Refresh list", "Queries the vendors again. This happens automatically on startup if the internet is reachable and offline mode is off."],
          ["Offline mode active", "Anvil does not access the internet. The saved list stays visible, downloads are turned off. ZIP files can still be installed via drag & drop or the install folder."],
          ["Not all sources reachable", "At least one vendor did not respond. Versions of the other products remain available."],
        ],
      },
      {
        heading: "Visual C++ Runtime",
        text: "Apache and PHP need the Microsoft Visual C++ Runtime. If it is missing or too old, a notice appears at the top. The installation asks for administrator rights once.",
      },
    ],
  },

  settings: {
    intro:
      "General Anvil settings. Everything is stored in `anvil.json` in the Anvil folder and is retained when you copy the folder or move it to a USB stick.",
    sections: [
      {
        heading: "Appearance and language",
        items: [
          ["Appearance", "Light or dark color scheme. System follows the Windows setting."],
          ["Language", "German or English. System follows the Windows language."],
        ],
      },
      {
        heading: "Startup",
        items: [
          [
            "Keep running in the notification area",
            "When you close the window, Anvil and the services keep running in the notification area next to the clock. Quit via the Anvil icon there.",
          ],
          ["Start services on startup", "Starts all installed services as soon as Anvil opens."],
          ["Start with Windows", "Anvil starts hidden in the notification area when you sign in."],
        ],
      },
      {
        heading: "HTTPS",
        text: "Makes https://localhost and https://name.localhost available. Anvil creates its own certificate for this. The setting takes effect on the next Apache start, set the HTTPS port under Services.",
        items: [
          [
            "Trust certificate",
            "For browsers not to show a warning, Windows has to trust the Anvil certificate. Windows asks for confirmation once. No administrator rights are required, the setting only applies to your user account.",
          ],
          ["Remove trust", "Removes the certificate from the Windows certificate store again."],
          ["Firefox", "Firefox uses its own store. If the warning stays, set `security.enterprise_roots.enabled` to `true` in `about:config`."],
        ],
      },
      {
        heading: "Internet",
        items: [
          ["Online", "On startup Anvil checks whether the internet is reachable, then refreshes the package list and reports newer versions in the same branch, e.g. PHP 8.3.10 → 8.3.14. Without a connection the saved list is used."],
          ["Offline mode", "Anvil never accesses the internet: no package downloads, no package list refresh, no Xdebug or runtime download."],
          ["Check now", "Looks for updates right away."],
        ],
      },
    ],
  },
};

export const HELP = { de, en };
