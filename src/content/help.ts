// SlaxxCOPY – help topics (German / English). Simple HTML.

export interface Topic {
  id: string;
  title: { de: string; en: string };
  body: { de: string; en: string };
}

export const HELP: Topic[] = [
  {
    id: 'start',
    title: { de: 'Erste Schritte', en: 'Getting started' },
    body: {
      de: `<p>SlaxxCOPY kann zwei Dinge:</p>
<ul>
<li><b>Image → Karte:</b> ein Disk-Image (z. B. Raspberry Pi OS, Linux, Retro-Systeme) auf eine SD-Karte oder einen USB-Stick schreiben.</li>
<li><b>Karte → Image:</b> eine SD-Karte komplett als Datei sichern, um sie später wiederherzustellen oder zu kopieren.</li>
</ul>
<p>Oben links wählst du die Richtung, dann Quelle und Ziel, dann <b>Start</b>. Rechts siehst du – wie bei X-Copy auf dem Amiga – Block für Block, wie weit Schreiben und Prüfen sind.</p>
<p>Es werden <b>nur Wechselmedien</b> angezeigt (SD-Karten, Kartenleser, USB-Sticks). Die Festplatte deines Computers erscheint nie in der Liste.</p>`,
      en: `<p>SlaxxCOPY does two things:</p>
<ul>
<li><b>Image → Card:</b> write a disk image (e.g. Raspberry Pi OS, Linux, retro systems) to an SD card or USB stick.</li>
<li><b>Card → Image:</b> back up a whole SD card as a file, to restore or copy it later.</li>
</ul>
<p>Choose the direction at the top left, then source and target, then <b>Start</b>. On the right you see – like X-Copy on the Amiga – block by block how far writing and verifying are.</p>
<p>Only <b>removable media</b> are listed (SD cards, card readers, USB sticks). Your computer's own disk never shows up in the list.</p>`,
    },
  },
  {
    id: 'write',
    title: { de: 'Image auf Karte schreiben', en: 'Write image to card' },
    body: {
      de: `<ol>
<li><b>Image → Karte</b> wählen.</li>
<li><b>Image wählen …</b> klicken oder die Datei einfach ins Fenster ziehen.</li>
<li>Die SD-Karte in der Liste anklicken. Karten, die zu klein sind, sind ausgegraut.</li>
<li><b>Schreiben starten</b> – du wirst noch einmal gefragt, ob die Karte wirklich überschrieben werden soll.</li>
<li>Je nach System fragt der Computer nach deinem Passwort (siehe <i>Rechte & Sicherheit</i>).</li>
</ol>
<p>Gepackte Images (<code>.img.xz</code>, <code>.img.gz</code>, <code>.zip</code>) musst du <b>nicht</b> vorher entpacken – SlaxxCOPY entpackt beim Schreiben.</p>
<p>Nach dem Schreiben wird die Karte (wenn eingeschaltet) geprüft und ausgeworfen. Unter macOS erscheint danach oft „Das Volume ist nicht lesbar“ – das ist bei Linux-Images normal: einfach <b>Auswerfen</b> klicken.</p>`,
      en: `<ol>
<li>Choose <b>Image → Card</b>.</li>
<li>Click <b>Choose image …</b> or simply drop the file into the window.</li>
<li>Click the SD card in the list. Cards that are too small are greyed out.</li>
<li><b>Start writing</b> – you are asked once more whether the card should really be overwritten.</li>
<li>Depending on the system, the computer asks for your password (see <i>Rights & safety</i>).</li>
</ol>
<p>Compressed images (<code>.img.xz</code>, <code>.img.gz</code>, <code>.zip</code>) do <b>not</b> need to be unpacked first – SlaxxCOPY unpacks while writing.</p>
<p>After writing, the card is verified (if switched on) and ejected. On macOS you will often see “The disk you inserted was not readable” afterwards – that is normal for Linux images: just click <b>Eject</b>.</p>`,
    },
  },
  {
    id: 'read',
    title: { de: 'Image von Karte erstellen', en: 'Create image from card' },
    body: {
      de: `<ol>
<li><b>Karte → Image</b> wählen.</li>
<li>Die SD-Karte in der Liste anklicken.</li>
<li><b>Speichern unter …</b> klicken und Namen und Ort der Datei festlegen.</li>
<li>Format wählen:
<ul><li><code>.img</code> – unkomprimiert, so groß wie die Karte, am schnellsten.</li>
<li><code>.img.gz</code> – gzip, schnell und deutlich kleiner.</li>
<li><code>.img.xz</code> – xz, am kleinsten, nutzt alle Prozessorkerne.</li></ul></li>
<li><b>Image erstellen</b> klicken.</li>
</ol>
<p><b>Nur belegten Bereich lesen:</b> liest nur bis zum Ende der letzten Partition. Eine 64-GB-Karte mit einem 4-GB-System ergibt so ein 4-GB-Image statt 64 GB – und das Image passt später auch auf kleinere Karten.</p>
<p>Die Zieldatei darf nicht auf der Karte selbst liegen.</p>`,
      en: `<ol>
<li>Choose <b>Card → Image</b>.</li>
<li>Click the SD card in the list.</li>
<li>Click <b>Save as …</b> and set the name and place of the file.</li>
<li>Choose a format:
<ul><li><code>.img</code> – uncompressed, as big as the card, fastest.</li>
<li><code>.img.gz</code> – gzip, fast and much smaller.</li>
<li><code>.img.xz</code> – xz, smallest, uses all processor cores.</li></ul></li>
<li>Click <b>Create image</b>.</li>
</ol>
<p><b>Read used area only:</b> reads only up to the end of the last partition. A 64 GB card holding a 4 GB system then gives a 4 GB image instead of 64 GB – and the image will later fit on smaller cards too.</p>
<p>The target file must not be on the card itself.</p>`,
    },
  },
  {
    id: 'grid',
    title: { de: 'Die Blockanzeige', en: 'The block display' },
    body: {
      de: `<p>Die beiden Felder rechts sind an <b>X-Copy</b> (Amiga) angelehnt. Jedes Feld hat 10 × 10 Kästchen, jedes Kästchen ist <b>1 %</b> des Images.</p>
<ul>
<li><b>Schreiben / Lesen</b> (links): <span class="k ok">W</span> bzw. <span class="k ok">R</span> = erledigt.</li>
<li><b>Prüfen</b> (rechts): <span class="k ver">V</span> = gelesen und identisch mit dem Image.</li>
<li><span class="k cur">▒</span> = wird gerade bearbeitet, <span class="k bad">E</span> = Fehler, <span class="k">·</span> = noch offen.</li>
</ul>
<p>Beim Prüfen wird die Karte noch einmal komplett gelesen und Byte für Byte mit dem Image verglichen. Ein <b>E</b> zeigt dir genau, in welchem Bereich die Karte falsche Daten liefert – meist ein Zeichen für eine defekte oder gefälschte Karte.</p>`,
      en: `<p>The two fields on the right are modelled on <b>X-Copy</b> (Amiga). Each field has 10 × 10 boxes, each box is <b>1 %</b> of the image.</p>
<ul>
<li><b>Write / Read</b> (left): <span class="k ok">W</span> or <span class="k ok">R</span> = done.</li>
<li><b>Verify</b> (right): <span class="k ver">V</span> = read back and identical to the image.</li>
<li><span class="k cur">▒</span> = in progress, <span class="k bad">E</span> = error, <span class="k">·</span> = still open.</li>
</ul>
<p>Verifying reads the whole card again and compares it byte by byte with the image. An <b>E</b> shows exactly in which area the card returns wrong data – usually a sign of a broken or fake card.</p>`,
    },
  },
  {
    id: 'formats',
    title: { de: 'Dateiformate', en: 'File formats' },
    body: {
      de: `<table>
<tr><td><code>.img</code> <code>.iso</code> <code>.raw</code> <code>.bin</code></td><td>Rohes Image, wird 1:1 geschrieben</td></tr>
<tr><td><code>.img.xz</code></td><td>xz-gepackt (z. B. Raspberry Pi OS, Armbian)</td></tr>
<tr><td><code>.img.gz</code></td><td>gzip-gepackt</td></tr>
<tr><td><code>.zip</code></td><td>ZIP-Archiv – das Image darin wird automatisch gefunden</td></tr>
</table>
<p>Das Format wird am Inhalt der Datei erkannt, nicht an der Endung.</p>`,
      en: `<table>
<tr><td><code>.img</code> <code>.iso</code> <code>.raw</code> <code>.bin</code></td><td>Raw image, written 1:1</td></tr>
<tr><td><code>.img.xz</code></td><td>xz compressed (e.g. Raspberry Pi OS, Armbian)</td></tr>
<tr><td><code>.img.gz</code></td><td>gzip compressed</td></tr>
<tr><td><code>.zip</code></td><td>ZIP archive – the image inside is found automatically</td></tr>
</table>
<p>The format is detected from the file contents, not from the file name.</p>`,
    },
  },
  {
    id: 'rights',
    title: { de: 'Rechte & Sicherheit', en: 'Rights & safety' },
    body: {
      de: `<p>Direkt auf eine Karte schreiben dürfen nur Administratoren. So läuft das je System:</p>
<ul>
<li><b>macOS:</b> Beim Start eines Vorgangs fragt macOS nach deinem Passwort. Nur dieser eine Zugriff wird erlaubt, die App selbst läuft weiter ohne Sonderrechte.</li>
<li><b>Linux:</b> Der Zugriff läuft über <code>udisks2</code>; es erscheint die normale Passwortabfrage deines Desktops.</li>
<li><b>Windows:</b> SlaxxCOPY startet mit Administratorrechten (Abfrage beim Öffnen der App).</li>
</ul>
<p>Sicherheitsregeln: Es werden nur Wechselmedien angezeigt, die Systemplatte ist nie dabei. Vor dem Schreiben prüft SlaxxCOPY noch einmal, ob die gewählte Karte noch da ist, und fragt nach einer Bestätigung.</p>`,
      en: `<p>Only administrators may write directly to a card. This is how it works on each system:</p>
<ul>
<li><b>macOS:</b> When a job starts, macOS asks for your password. Only this one access is granted; the app itself keeps running without special rights.</li>
<li><b>Linux:</b> Access goes through <code>udisks2</code>; your desktop's normal password prompt appears.</li>
<li><b>Windows:</b> SlaxxCOPY starts with administrator rights (prompt when opening the app).</li>
</ul>
<p>Safety rules: only removable media are listed, the system disk is never included. Before writing, SlaxxCOPY checks again that the chosen card is still there and asks for confirmation.</p>`,
    },
  },
  {
    id: 'trouble',
    title: { de: 'Probleme lösen', en: 'Troubleshooting' },
    body: {
      de: `<dl>
<dt>Meine Karte erscheint nicht.</dt><dd>Karte neu einstecken und kurz warten. Manche eingebauten Kartenleser zeigen eine Karte erst, wenn sie im Finder/Explorer einmal erkannt wurde.</dd>
<dt>„Karte ist schreibgeschützt“</dt><dd>Den kleinen Schieber an der Seite der SD-Karte (bzw. des Adapters) nach oben schieben.</dd>
<dt>„Lässt sich nicht aushängen“</dt><dd>Fenster und Programme schließen, die Dateien von der Karte geöffnet haben.</dd>
<dt>Prüfung meldet Fehler (E)</dt><dd>Erneut versuchen, ggf. mit anderem Kartenleser. Bleiben Fehler an derselben Stelle, ist die Karte defekt oder gefälscht (meldet mehr Speicher, als sie hat).</dd>
<dt>Sehr langsam</dt><dd>Die Geschwindigkeit hängt fast nur von Karte und Kartenleser ab. Karten mit „A1/A2“ oder „U3/V30“ sind deutlich schneller.</dd>
</dl>`,
      en: `<dl>
<dt>My card does not show up.</dt><dd>Re-insert the card and wait a moment. Some built-in card readers only show a card once Finder/Explorer has detected it.</dd>
<dt>“Card is write-protected”</dt><dd>Push the small switch on the side of the SD card (or adapter) up.</dd>
<dt>“Cannot be unmounted”</dt><dd>Close windows and programs that have files from the card open.</dd>
<dt>Verify reports errors (E)</dt><dd>Try again, possibly with another card reader. If errors stay in the same place, the card is broken or fake (reports more space than it has).</dd>
<dt>Very slow</dt><dd>Speed depends almost only on card and card reader. Cards marked “A1/A2” or “U3/V30” are much faster.</dd>
</dl>`,
    },
  },
];
