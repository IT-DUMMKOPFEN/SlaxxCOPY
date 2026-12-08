<p align="center"><img src="design/logo-512.png" width="160" alt="SlaxxCOPY"></p>

<h1 align="center">SlaxxCOPY</h1>
<p align="center"><b>Images auf SD-Karten schreiben · Images von SD-Karten erstellen</b><br>macOS (Apple Silicon) · Windows · Linux (AppImage / .deb)<br><i>Done by IT-DUMMKOPFEN</i></p>

<p align="center"><img src="design/screenshot.png" width="820" alt="SlaxxCOPY"></p>

---

## 🇩🇪 Deutsch

SlaxxCOPY schreibt Disk-Images (Raspberry Pi OS, Linux, Retro-Systeme …) auf SD-Karten und USB-Sticks und sichert SD-Karten als Image-Datei. Die Blockanzeige rechts ist an **X-Copy** auf dem Amiga angelehnt: ein Feld für Schreiben bzw. Lesen, daneben eins für das Prüfen – jedes Kästchen ist 1 % des Images.

### Funktionen
- **Image → Karte:** `.img`, `.iso`, `.raw`, `.bin`, `.img.xz`, `.img.gz`, `.zip` – gepackte Images werden beim Schreiben entpackt, ohne Zwischendatei
- **Karte → Image:** als `.img`, `.img.gz` oder `.img.xz` (mehrere Prozessorkerne); auf Wunsch nur bis zum Ende der letzten Partition (MBR und GPT) – ergibt kleine Images, die auch auf kleinere Karten passen
- **Prüfen Block für Block:** die Karte wird zurückgelesen und Byte für Byte verglichen, fehlerhafte Bereiche erscheinen als rotes **E**
- **Sicherheit:** nur Wechselmedien (SD, MMC, USB) werden angezeigt, die Systemplatte nie; Bestätigung vor dem Überschreiben; die Auswahl wird vor jedem Vorgang erneut geprüft
- Karte auswerfen nach Abschluss, Image per Drag & Drop, Liste der Karten aktualisiert sich selbst
- **Deutsch & Englisch** inklusive Hilfe und Info

### Rechte
| System | Zugriff auf die Karte |
|---|---|
| macOS | Passwortabfrage beim Start eines Vorgangs (über `authopen`, nur für diese eine Karte) |
| Linux | über `udisks2` mit der normalen Passwortabfrage des Desktops |
| Windows | die App startet mit Administratorrechten |

### Download
Die fertigen Programme liegen unter **[Releases](https://github.com/IT-DUMMKOPFEN/SlaxxCOPY/releases)** (sobald eine Version getaggt ist), Zwischenstände als *Artifacts* bei den [Actions](https://github.com/IT-DUMMKOPFEN/SlaxxCOPY/actions).

| System | Datei |
|---|---|
| macOS (Apple Silicon M1–M4) | `SlaxxCOPY-x.y.z-macOS-AppleSilicon.dmg` |
| Windows 10/11 | `SlaxxCOPY-x.y.z-Windows-Setup.exe` (Installer) oder `…-Portable.exe` |
| Linux (normale App) | `SlaxxCOPY-x.y.z-Linux-x86_64.tar.gz` – entpacken, `./install.sh` |
| Linux (Alternativen) | `SlaxxCOPY-x.y.z-Linux-x86_64.AppImage` oder `…-Linux-amd64.deb` |

**macOS:** DMG öffnen, SlaxxCOPY in „Programme“ ziehen. Weil die App nicht von Apple notarisiert ist, einmalig im Terminal:
```
xattr -cr /Applications/SlaxxCOPY.app
```

**Linux (normale App):** `.tar.gz` entpacken und im Ordner `./install.sh` ausführen. SlaxxCOPY landet in `~/IT-Dummkopfen/SlaxxCOPY` und im Startmenü, ohne Root-Rechte. Entfernen mit `~/IT-Dummkopfen/SlaxxCOPY/install.sh --remove`.

### Selbst bauen
Benötigt Rust, Node.js 22 und unter Linux die WebKitGTK-Pakete (siehe Workflow).
```
npm install
npm run dev          # App im Entwicklungsmodus starten
npm run build        # App bauen
npm run web          # nur die Oberfläche im Browser, Demo-Modus (http://localhost:5174)
npm run check        # Typprüfung
npm test             # Texte DE/EN vollständig
cargo test --manifest-path src-tauri/Cargo.toml   # Kopier-Engine, Partitionen, xz/gz/zip
```
Die GitHub-Action `.github/workflows/build.yml` baut bei jedem Push alle drei Versionen und bei einem Tag `v*` ein Release.

Technik: **Tauri 2** (Rust) + **Svelte 5** + TypeScript · gzip: **flate2** · xz: **lzma-rust2** · ZIP: **zip** · Linux: **zbus** (udisks2) · Schriften: Press Start 2P und Silkscreen (SIL OFL).

---

## 🇬🇧 English

SlaxxCOPY writes disk images (Raspberry Pi OS, Linux, retro systems …) to SD cards and USB sticks and backs up SD cards as image files. The block display on the right is modelled on **X-Copy** on the Amiga: one field for writing or reading, next to it one for verifying – each box is 1 % of the image.

### Features
- **Image → Card:** `.img`, `.iso`, `.raw`, `.bin`, `.img.xz`, `.img.gz`, `.zip` – compressed images are unpacked while writing, no temporary file
- **Card → Image:** as `.img`, `.img.gz` or `.img.xz` (multi-core); optionally only up to the end of the last partition (MBR and GPT) – small images that fit on smaller cards too
- **Verify block by block:** the card is read back and compared byte by byte, bad areas show up as a red **E**
- **Safety:** only removable media (SD, MMC, USB) are listed, never the system disk; confirmation before overwriting; the selection is checked again before every job
- Eject card when done, drag & drop images, the card list updates by itself
- **German & English** including help and info

### Rights
macOS asks for your password when a job starts (via `authopen`, for this one card only) · Linux uses `udisks2` with the desktop's normal password prompt · Windows starts the app with administrator rights.

### Download
See **[Releases](https://github.com/IT-DUMMKOPFEN/SlaxxCOPY/releases)**. Linux normal app: unpack the `.tar.gz` and run `./install.sh` (installs to `~/IT-Dummkopfen/SlaxxCOPY` with a menu entry, no root). macOS: not notarized – run once `xattr -cr /Applications/SlaxxCOPY.app`.

### Build
```
npm install
npm run dev
npm run build
```

### License
GPL-3.0-or-later – see [LICENSE](LICENSE).
