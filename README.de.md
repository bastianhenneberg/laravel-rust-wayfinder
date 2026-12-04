# Laravel Rust Wayfinder

Dein Frontend verlinkt deine Rust-Handler, statt URLs abzutippen. `wayfinder:generate` schreibt für jeden Handler eine typisierte TypeScript-Funktion: Aus `update(user.id)` wird `{ url: '/users/42', method: 'put' }`, und ein umbenannter Handler oder ein fehlender Parameter fällt bei `tsc` auf, statt einen Link zu brechen.

Typisierte TypeScript-Routenfunktionen für Anwendungen mit [Laravel for Rust](https://laravel.com/rust/docs), im Stil von [Laravel Wayfinder](https://github.com/laravel/wayfinder).

Dies ist ein Community-Paket. Es wird nicht von Laravel erstellt, gepflegt oder empfohlen. English: [README.md](https://github.com/bastianhenneberg/laravel-rust-wayfinder/blob/main/README.md).

```tsx
import { Form, Link } from '@inertiajs/react';
import { show, update } from '@/actions/app/http/handlers/users';

<Link href={show.url(user.id)}>{user.name}</Link>;
<Form action={update(user.id)}>…</Form>;
```

- **Typisiert.** Jede Funktion kennt die Parameter ihrer Route: `show()` ohne Benutzer ist ein Typfehler.
- **Kleine Bundles.** Jeder Handler ist ein eigener Export, eine Seite bündelt also nur die Routen, die sie importiert. Es gibt keine Routentabelle für jeden Besucher, auch nicht auf der Login-Seite.
- **Kodiert wie das Framework.** Parameter werden prozentkodiert wie bei `route!` (RFC 3986), ein Platzhalter `{*path}` behält seine Schrägstriche, und `.` oder `..` können die Route nicht verlassen.
- **Keine Laufzeitkosten.** Das Paket fügt einen Konsolenbefehl hinzu. Während die Anwendung Anfragen beantwortet, läuft nichts davon.

## Herkunft

Generator und TypeScript-Laufzeit sind aus dem Wayfinder-Entwurf für Laravel for Rust übernommen ([laravel/rust-framework#9](https://github.com/laravel/rust-framework/pull/9), MIT), der ungemergt geschlossen wurde. Importpfade und die Form `{ url, method }` sind dieselben: Liefert das Framework das eines Tages selbst, funktionieren die Seiten weiter. Anders als der Entwurf liest das Paket nur die öffentliche Routentabelle des Frameworks und läuft deshalb auf dem veröffentlichten `laravel-rust` 0.2; die typisierten Seiten-Props des Entwurfs fehlen. Siehe `CHANGELOG.md`.

## Voraussetzungen

- Rust 1.99 oder neuer
- `laravel-rust` 0.2
- TypeScript im Frontend (geprüft mit 7). Kein npm-Paket: Die Laufzeit kommt mit der Crate, und der Befehl schreibt sie in deine Anwendung.

## 1. Installieren

```sh
cargo add laravel-rust-wayfinder
```

## 2. Provider registrieren

In `src/app.rs`, in der Kette von `Application::configure()`:

```rust,ignore
use laravel::Application;
use laravel_rust_wayfinder::WayfinderServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(WayfinderServiceProvider::new());
    });
```

## 3. Migrieren

Nichts zu migrieren: Das Paket hat keine Tabellen.

## 4. Benutzer anbinden

Nichts anzubinden: Das Paket kennt deine Benutzer nicht. Wer eine Route öffnen darf, entscheidet weiterhin der Server mit Middleware und Policies. Ein Link, den jemand nicht sehen darf, gehört nicht auf die Seite; seine URL zu verstecken schützt nichts, denn das Bundle einer Admin-Seite enthält ihre URLs so oder so.

## 5. Was nur deine Anwendung weiß

Welche Handler eine Seite verlinken darf. Module oder einzelne Handler lässt `except` weg:

```rust,ignore
use laravel_rust_wayfinder::WayfinderServiceProvider;

WayfinderServiceProvider::new().except(["app::http::handlers::internal", "app::http::handlers::health::show"]);
```

## 6. Einschalten

Funktionen erzeugen und einchecken:

```sh
laravel wayfinder:generate
```

Das Paket hat keinen Feature-Flag: Es fügt einen Konsolenbefehl hinzu und nichts, was beim Beantworten von Anfragen läuft, es gibt also nichts zu schalten.

## Was erzeugt wird

Jedes Handler-Modul bekommt eine Datei unter seinem Pfad, jeder Handler wird in camelCase exportiert:

| Handler | Import |
| --- | --- |
| `app::http::handlers::users::show` | `import { show } from '@/actions/app/http/handlers/users'` |
| `app::http::handlers::profile::two_factor::store` | `import { store } from '@/actions/app/http/handlers/profile/two_factor'` |
| `laravel_rust_permissions::roles::index` | `import { index } from '@/actions/laravel_rust_permissions/roles'` |

Routen eines Pakets entstehen mit dem Präfix, das deine Anwendung ihnen gegeben hat. Ein Handler mit dem Namen eines reservierten JavaScript-Worts, etwa `delete`, heißt im Export `deleteMethod`. Jede Datei hat zusätzlich einen Default-Export aller Funktionen; importiere trotzdem einzeln, nur dann lässt der Bundler den Rest weg.

Die Funktionen liegen in `resources/js/actions`, die kleine gemeinsame Laufzeit in `resources/js/wayfinder/index.ts`. Ersetzt oder gelöscht werden nur Dateien, die mit der Kopfzeile des Befehls beginnen, die sie als erzeugt kennzeichnet; eigene Dateien in diesen Ordnern bleiben.

Manche Routen bekommen keine Funktion, und der Befehl sagt, warum:

- Closures, Weiterleitungen und Views haben keinen Handler zum Importieren.
- Eine Route, die jede Methode beantwortet, wie ein Fallback.
- Ein generischer Handler, der keine einzelne Funktion zum Importieren hat.
- Die Handler des Frameworks (`laravel::…`), die von `laravel-rust-devtools` und die in `except`.
- Ein Handler mit mehr als einer URI, die auch `route!` nicht verlinken kann: Der Befehl warnt davor.
- Zwei Handler, deren Namen in camelCase gleich sind, etwa `show_user` und `showUser`: Der Befehl warnt davor.

## Die Funktionen nutzen

### Parameter

Parameter füllen die Platzhalter der Route wie `route!`: zuerst die einer Domain, dann die des Pfads. Übergib einen einzelnen Wert, ein Array in Reihenfolge oder ein Objekt mit Namen:

```ts
// route.get("/posts/{post}/comments/{comment}", comments::show);

show([1, 2]); // { url: '/posts/1/comments/2', method: 'get' }
show({ post: 1, comment: 2 });
```

Optionale Parameter am Ende dürfen fehlen, aber nicht übersprungen werden: `/archive/{year?}/{month?}` kann keinen Monat ohne Jahr verlinken. Ein fehlender oder leerer Parameter wirft einen Fehler und ist vorher schon ein Typfehler. Ein Parameter mit Modellfeld, `{post:slug}`, nimmt den Wert selbst: `show(post.slug)`.

### Query-Strings

```ts
index.url({ query: { page: 2, tags: ['rust', 'php'] } }); // '/users?page=2&tags%5B%5D=rust&tags%5B%5D=php'
show(1, { query: { tab: 'posts' } }); // { url: '/users/1?tab=posts', method: 'get' }
index.url({ mergeQuery: { page: 3, sort: null } }); // behält die übrigen Parameter der Seite, entfernt `sort`
```

Arrays und verschachtelte Objekte nutzen die Klammer-Schreibweise, die `Query<T>` des Frameworks liest; Wahrheitswerte werden zu `1` und `0`. Beim Rendern auf dem Server gibt es keine aktuelle Seite, `mergeQuery` fügt dann nur hinzu.

### Methoden und Formulare

Eine Funktion nutzt die erste Methode ihrer Route und hat eine Funktion je Methode:

```ts
// route.on(&[Method::PUT, Method::PATCH], "/users/{user}", users::update);

update(1); // { url: '/users/1', method: 'put' }
update.patch(1); // { url: '/users/1', method: 'patch' }
```

HTML-Formulare senden nur `GET` und `POST`; `form` übermittelt `PUT`, `PATCH` und `DELETE` deshalb per `_method`, das das Framework liest:

```tsx
update.form(1); // { action: '/users/1?_method=PUT', method: 'post' }

<form {...update.form(user.id)}>…</form>;
```

Inertias `<Form>`, `useForm` und `router` nehmen die Funktion selbst: `<Form action={update(user.id)}>`.

## Ohne Inertia

Es ändert sich nichts: Die Funktionen liefern einfache URLs und Methoden. Nutze `show.url(id)` in einem `<a href>`, `update.form(id)` an einem `<form>` oder `fetch(show.url(id))`.

## Konsolenbefehle

| Befehl | Was er tut |
| --- | --- |
| `wayfinder:generate` | Schreibt die Funktionen nach `resources/js`. |
| `wayfinder:generate --path frontend/src` | Schreibt sie woandershin, relativ zur Anwendung. |
| `wayfinder:generate --check` | Schreibt nichts und schlägt mit den Dateien fehl, die sich ändern würden. Für die CI. |

Routen ändern sich nur, wenn die Anwendung neu kompiliert wird. Erzeuge die Funktionen also nach einer Routenänderung und in der Entwicklung beim Start, vor `serve`:

```sh
laravel wayfinder:generate && laravel serve
```

Prüfe in der CI, dass die eingecheckten Dateien aktuell sind; dann lässt sich das Frontend ohne Rust-Bau prüfen und bauen:

```sh
laravel wayfinder:generate --check
```

## Konfiguration

| Builder-Methode | Vorgabe | Was sie tut |
| --- | --- | --- |
| `except([..])` | `laravel`, `laravel_rust_devtools` | Lässt die Handler dieser Module oder diese Handler weg, zusätzlich zu den Vorgaben. |

## Testen

Die erzeugten Dateien gehören zu deiner Anwendung: Teste deine Seiten mit ihnen, wie sie sind. In einem Rust-Test schlägt `app.command("wayfinder:generate --check").await.assert_successful()` fehl, wenn jemand eine Route geändert und das Erzeugen vergessen hat.

## Entwickeln

```sh
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
WAYFINDER_BLESS=1 cargo test --test generate   # tests/fixtures/generated nach einer gewollten Änderung neu schreiben
npm ci && npm run check && npm test             # die Laufzeit: Typen, Format, Lint, Vitest
cargo deny check
scripts/rust-like-ci.sh                         # der Rust-Job der CI mit ihrer Rust-Version, in Docker
```

Die Tests brauchen keine Datenbank, keine `.env` und keinen Server.

## Lizenz

MIT. Siehe `LICENSE`.
