Anvil 1.0.0 – Portable dev stack for Windows
============================================

Anvil runs Apache, PHP, MariaDB, MySQL, PostgreSQL, phpMyAdmin, Adminer,
Mailpit, Composer and Node.js on your machine with no installation and no
administrator rights. Everything lives in the folder next to anvil.exe.
Move the folder, start it, done.


Requirements
------------
- Windows 10 or 11 (64-bit)
- Microsoft Edge WebView2 (already included in Windows 11 and current
  Windows 10 builds)
- Microsoft Visual C++ Runtime: Anvil checks whether it is present and
  recent enough, and offers to install it if needed.


First start
-----------
1. Extract the archive into its own empty folder, e.g. C:\Anvil
   (avoid read-only locations such as C:\Program Files).
2. Run anvil.exe. A short introduction walks you through the app.
3. Under "Packages", download the versions of Apache, PHP, the database
   etc. that you want. You can also drag a ZIP file onto the window or drop
   it into the install\ folder; Anvil detects the package type itself.
4. Start the servers under "Services".

On first start, Anvil creates these folders next to anvil.exe:

  bin\        installed programs (Apache, PHP, databases, ...)
  data\       database files, one folder per version series
  etc\        generated configuration (httpd.conf, php.ini, my.ini, SSL)
  www\        your projects
  logs\       logs of all services
  templates\  your own configuration templates (see README.txt inside)
  install\    drop ZIP files here = automatic installation
  tmp\        temporary files
  anvil.json  all settings


Addresses
---------
  http://localhost                 folder www\
  http://project.localhost         folder www\project\
  http://localhost/phpmyadmin      phpMyAdmin (logs in as root)
  http://localhost/adminer         Adminer (MariaDB, MySQL, PostgreSQL)
  http://localhost:8025            Mailpit (captured e-mails)
  SMTP for PHP mail                localhost:1025
  MariaDB / MySQL                  localhost:3306, user root
  PostgreSQL                       localhost:5432, user postgres

Every folder in www\ automatically becomes its own site at name.localhost,
without a hosts file entry.
HTTPS can be turned on in the settings. Anvil creates its own local
certificate authority for it; Windows asks once whether to trust it.
The ports (defaults: 80, 443, 3306, 5432, 1025, 8025) can be changed under
"Services". MariaDB and MySQL both use port 3306; to run them side by side,
one of them needs a different port. PostgreSQL runs independently.


The pages
---------
  Services       start servers one by one or all at once (Ctrl+Shift+S),
                 choose version and port, hide the ones you don't need
  Projects       create projects and open them in the browser, Explorer,
                 terminal or VS Code; built-in file editor with tabs,
                 syntax highlighting and find/replace
  Logs           all log files live, with filter and highlighting
  Apache         httpd.conf values and modules via checkboxes
  PHP            php.ini values, extensions and Xdebug (downloaded to match
                 the PHP version)
  Databases      my.ini and PostgreSQL values, query logs, delete the data
                 folder of a version series (e.g. for a downgrade)
  Packages       install, update and remove versions
  Settings       appearance, language, startup, HTTPS, offline mode

Every page has detailed help (question mark next to the title, or F1).
Ctrl+1 to Ctrl+8 switch directly between the pages.


Good to know
------------
- Closing the window only hides Anvil in the notification area (tray);
  the services keep running. "Quit Anvil" in the tray menu ends Anvil and
  all services.
- "Start with Windows" adds Anvil to the current user's autostart
  (no administrator rights needed).
- The terminal inside Anvil has PHP, Composer, Node.js and the database
  clients of the selected versions on its PATH, without changing the
  system PATH.
- Anvil rewrites httpd.conf, php.ini and my.ini on every start. Changes made
  in the app take effect after restarting the service; a notice offers the
  restart right away. For anything beyond that, use your own templates in
  templates\.
- In offline mode Anvil never accesses the internet. ZIP files can still be
  installed via drag & drop or the install\ folder.


Uninstall
---------
Quit Anvil and delete the folder. If you enabled them, first turn off
"Start with Windows" in the settings and choose "Remove trust" for the
HTTPS certificate.


License: GPL-3.0-or-later, source code: https://github.com/sjanzon/anvil
The license texts are in LICENSE.txt and THIRD-PARTY-LICENSES.txt.
