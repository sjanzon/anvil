# Anvil

**English** · [Deutsch](README.de.md)

A portable development stack for Windows. Anvil runs Apache, PHP, MariaDB, MySQL, PostgreSQL, phpMyAdmin, Adminer, Mailpit,
Composer and Node.js without installation and without administrator rights. Everything lives in the folder next to
`anvil.exe`: move the folder, start it, done.

![The services page of Anvil with running Apache, MariaDB and PostgreSQL servers](docs/images/en/services.png)

**Contents:** [Features](#features) · [Getting started](#getting-started) · [Addresses](#addresses) ·
[Folders](#folders) · [Security and privacy](#security-and-privacy) · [Known limitations](#known-limitations) ·
[Building from source](#building-from-source) · [Contributing](#contributing) · [License](#license)

## Features

### Every folder is a site

Each folder in `www\` is available at its own address: `www\shop\` becomes `http://shop.localhost`, without an entry in the
hosts file. HTTPS can be turned on in the settings, Anvil then creates its own local certificate authority.

![The list of projects with their addresses](docs/images/en/projects.png)

### Several versions side by side

Download the versions you need and switch between them with a click. Checksums are verified wherever the vendor publishes
them. You can also drag a ZIP file onto the window or put it into `install\`, Anvil detects the package itself.

![The packages page with several installed versions of PHP](docs/images/en/packages.png)

### Built-in file editor

Edit files with tabs, syntax highlighting and find/replace, or open the project in VS Code, Explorer or a terminal. The
terminal has PHP, Composer, Node.js and the database clients on its `PATH`, your system `PATH` stays unchanged.

![The editor with the file tree of a project](docs/images/en/editor.png)

### Configuration without editing config files

Change the most important values of `php.ini`, `httpd.conf`, `my.ini` and PostgreSQL in the app, turn extensions and Apache
modules on and off, and set up Xdebug, which is downloaded to match your PHP version. For everything else, use your own
templates in `templates\`.

![The PHP page with Xdebug and php.ini values](docs/images/en/php.png)

### And also

- All log files live, with filter and highlighting
- Mailpit catches the emails your projects send
- phpMyAdmin and Adminer log in automatically
- Light and dark theme, English and German
- Detailed help on every page (`F1`)
- Offline mode without any internet access

![The services page in the light theme](docs/images/en/light.png)

The screenshots show sample data.

## Getting started

Requires 64-bit Windows 10 or 11 and Microsoft Edge WebView2, which current Windows versions already include. Anvil checks
whether the Microsoft Visual C++ Runtime is recent enough and offers to install it. Only that step needs administrator rights.

1. Download the ZIP file from the [releases](../../releases), or [build Anvil yourself](#building-from-source).
2. Extract it into its own empty folder, for example `C:\Anvil`. Avoid read-only locations such as `C:\Program Files`.
3. Run `anvil.exe`. A short introduction shows you around.
4. Download Apache, PHP and a database under **Packages**.
5. Start the servers under **Services**.

`anvil.exe` is not signed, so Windows may show a warning. In that case, click “More info” and then “Run anyway”.

Closing the window only hides Anvil in the notification area, the services keep running. “Quit Anvil” in the tray menu ends
everything.

**Uninstalling:** If you enabled them, turn off “Start with Windows” and choose “Remove trust” for the HTTPS certificate in
the settings. Then quit Anvil and delete the folder.

## Addresses

| Address | Content |
|---|---|
| `http://localhost` | Folder `www\` |
| `http://project.localhost` | Folder `www\project\` |
| `http://localhost/phpmyadmin` | phpMyAdmin |
| `http://localhost/adminer` | Adminer for MariaDB, MySQL and PostgreSQL |
| `http://localhost:8025` | Mailpit |
| `localhost:1025` | SMTP for emails from PHP |
| `localhost:3306` | MariaDB or MySQL, user `root`, no password |
| `localhost:5432` | PostgreSQL, user `postgres`, no password |

All ports can be changed under **Services**. To run MariaDB and MySQL at the same time, give one of them a different port.

## Folders

Anvil creates these folders next to `anvil.exe`:

| Folder | Content |
|---|---|
| `bin` | Installed programs |
| `data` | Database files, one folder per version series |
| `etc` | Generated configuration and certificates |
| `www` | Your projects |
| `logs` | Logs of all services |
| `templates` | Your own configuration templates |
| `install` | ZIP files placed here are installed automatically |
| `tmp` | Temporary files |
| `anvil.json` | All settings |

## Security and privacy

**Anvil is made for local development, not for public servers.**

- The database users have no password. Databases and Mailpit only listen on `127.0.0.1`, and phpMyAdmin and Adminer only
  accept requests from your own computer.
- Apache listens on all network interfaces. If the Windows firewall allows it, other devices in your network can open the
  content of `www\`.
- The key of the local certificate authority is stored in `etc\ssl`. Never share this folder, especially if Windows trusts the
  certificate.
- Anvil needs no account and sends no usage data. It goes online to load the list of available versions, also at startup, and to
  download packages. Offline mode turns this off.

## Known limitations

- Anvil only runs on Windows (x64).
- Error messages that come from Windows itself appear in the language of Windows.

## Building from source

You need Windows, [Node.js](https://nodejs.org/), [Rust](https://rustup.rs/) and the
[prerequisites of Tauri](https://tauri.app/start/prerequisites/) (Microsoft C++ Build Tools and WebView2).

```powershell
npm install
npm run tauri dev
```

Debug builds use the folder `runtime\` in the repository instead of the folder of `anvil.exe`. The environment variable
`ANVIL_ROOT` selects a different one.

| Command | Purpose |
|---|---|
| `npm run build:portable` | Build `src-tauri\target\release\anvil.exe` |
| `npm run check` | Check the types of the user interface |
| `cargo test` in `src-tauri` | Run the tests of the backend |

| Folder | Content |
|---|---|
| `src` | User interface (Svelte 5, TypeScript) |
| `src-tauri/src` | Backend (Rust, Tauri 2) |
| `src-tauri/templates` | Templates for the configuration files and the start page |
| `scripts` | Collects the licenses of the included libraries for the release archive |
| `docs/release` | Text files for the release archive |
| `docs/images` | Images for the READMEs |

## Contributing

Bug reports and suggestions are welcome in the [issues](../../issues). For bugs, please include your Windows version, the versions
of the affected packages and the relevant log. Code comments and commit messages are in English.

## License

Copyright © 2026 Sven Janzon

Anvil is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as
published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
It comes without any warranty. See [LICENSE](LICENSE) for details.

The licenses of the libraries included in `anvil.exe` are listed in `THIRD-PARTY-LICENSES.txt` in the release archive.

Apache, PHP, the databases and the other packages are not part of Anvil. They are downloaded from their vendors and have their
own licenses. Anvil is not affiliated with these projects, their names are trademarks of their respective owners.
