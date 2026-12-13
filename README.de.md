# Laravel Rust Wayfinder

Dein Frontend verlinkt deine Rust-Handler, statt URLs abzutippen, und kennt die Props jeder Seite, statt sie abzuschreiben. `wayfinder:generate` schreibt für jeden Handler eine typisierte TypeScript-Funktion – aus `update(user.id)` wird `{ url: '/users/42', method: 'put' }` – und für jede Inertia-Seite einen Typ ihrer Props. Ein umbenannter Handler, ein fehlender Parameter oder eine umbenannte Prop fällt bei `tsc` auf, statt einen Link zu brechen oder eine Seite leer zu lassen.

Typisierte TypeScript-Routenfunktionen und Seiten-Props für Anwendungen mit [Laravel for Rust](https://laravel.com/rust/docs), im Stil von [Laravel Wayfinder](https://github.com/laravel/wayfinder).

Dies ist ein Community-Paket. Es wird nicht von Laravel erstellt, gepflegt oder empfohlen. English: [README.md](https://github.com/bastianhenneberg/laravel-rust-wayfinder/blob/main/README.md).

**Frühe Version.** Dieses Paket ist jung, seine API kann sich bis 1.0 noch ändern. Die Versionen folgen semver: Eine Änderung, die bestehenden Code bricht, kommt mit einer neuen Minor-Version (0.x) und einem Eintrag in CHANGELOG.md. Es ist bereits in einer echten Anwendung im Einsatz. Sicherheitslücken bitte vertraulich melden, wie in [SECURITY.md](https://github.com/bastianhenneberg/laravel-rust-wayfinder/blob/main/SECURITY.md) beschrieben.

```tsx
import { Form, Link } from '@inertiajs/react';
import { show, update } from '@/actions/app/http/handlers/users';

<Link href={show.url(user.id)}>{user.name}</Link>;
<Form action={update(user.id)}>…</Form>;
```

- **Typisiert.** Jede Funktion kennt die Parameter ihrer Route: `show()` ohne Benutzer ist ein Typfehler.
- **Kleine Bundles.** Jeder Handler ist ein eigener Export, eine Seite bündelt also nur die Routen, die sie importiert. Es gibt keine Routentabelle für jeden Besucher, auch nicht auf der Login-Seite.
- **Kodiert wie das Framework.** Parameter werden prozentkodiert wie bei `route!` (RFC 3986), ein Platzhalter `{*path}` behält seine Schrägstriche, und `.` oder `..` können die Route nicht verlassen.
- **Props aus Rust-Typen.** Die Props einer Seite sind ein Struct mit `#[derive(Page)]`; der Compiler prüft den Handler, `tsc` die Seite.
- **Keine Laufzeitkosten.** Das Paket fügt einen Konsolenbefehl hinzu und Derives, die nur die Props bauen, die ein Handler rendert.

## Herkunft

Generator und TypeScript-Laufzeit sind aus dem Wayfinder-Entwurf für Laravel for Rust übernommen ([laravel/rust-framework#9](https://github.com/laravel/rust-framework/pull/9), MIT), der ungemergt geschlossen wurde. Importpfade und die Form `{ url, method }` sind die des Entwurfs; der aktuelle Entwurf des Frameworks ist ein eigener Ansatz (siehe [Warum ein Struct und warum ts-rs](#warum-ein-struct-und-warum-ts-rs)). Anders als der Entwurf liest das Paket nur die öffentliche Routentabelle des Frameworks und läuft deshalb auf dem veröffentlichten `laravel-rust` 0.3. Die typisierten Seiten-Props des Entwurfs brauchten Änderungen am Framework; Version 0.2 typisiert sie stattdessen mit eigenen Derives (siehe [Seiten-Props](#seiten-props)). Siehe `CHANGELOG.md`.

## Voraussetzungen

- Rust 1.99 oder neuer
- `laravel-rust` 0.3
- Für Seiten-Props: [`ts-rs`](https://crates.io/crates/ts-rs) 12 in deiner Anwendung, für die Typen, die deine Props nutzen
- TypeScript im Frontend (geprüft mit 7). Kein npm-Paket: Die Laufzeit kommt mit der Crate, und der Befehl schreibt sie in deine Anwendung.

## 1. Installieren

```sh
cargo add laravel-rust-wayfinder
```

## 2. Provider registrieren

In `src/app.rs`, in der Kette von `Application::configure()`:

```rust,no_run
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

```rust,no_run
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

Die Funktionen liegen in `resources/js/actions`, die kleine gemeinsame Laufzeit in `resources/js/wayfinder/index.ts`. Ersetzt oder gelöscht werden nur Dateien, die mit der Kopfzeile des Befehls beginnen, `` // Generated by `wayfinder:generate`. Do not edit. ``; eigene Dateien und Ordner dort bleiben. Liegt eine eigene Datei, wo eine erzeugte hingehört, oder ein symbolischer Link auf dem Weg dorthin, schreibt der Befehl nichts und nennt den Pfad, damit du ihn verschieben kannst. Jede Datei entsteht zuerst unter einem neuen Zufallsnamen daneben (`.wayfinder-…`) und wird dann umbenannt, sodass Vite sie nie halb geschrieben sieht; scheitert das Schreiben, wird diese Datei wieder gelöscht. Ein Lauf, der beim Schreiben abgebrochen wird, kann sie nicht mehr löschen: Der nächste Lauf nennt eine solche `.wayfinder-…`-Datei, und du löschst sie. Ein Handler mit Unicode-Namen wie `grüße::sag_über` bekommt seine Funktion ebenfalls, denn jeder Rust-Bezeichner (Unicodes XID) ist auch einer in TypeScript: `sagÜber` in `…/grüße.ts`. Dateinamen werden in der zusammengesetzten Unicode-Form (NFC) verglichen, in der Rust Bezeichner schreibt; ein Dateisystem, das sie zerlegt auflistet wie HFS+ unter macOS, ändert also nichts. Unter Linux sind ein zusammengesetzter und ein zerlegter Name zwei Dateien: Eine zerlegte Kopie einer erzeugten Datei, etwa von einem solchen Mac kopiert, bleibt liegen, bis du sie löschst.

Manche Routen bekommen keine Funktion, und der Befehl sagt, warum:

- Closures, Weiterleitungen und Views haben keinen Handler zum Importieren.
- Eine Route, die jede Methode beantwortet, wie ein Fallback.
- Ein generischer Handler, der keine einzelne Funktion zum Importieren hat.
- Die Handler des Frameworks (`laravel::…`), die von `laravel-rust-devtools` und die in `except`. Ein Eintrag in `except`, der auf keinen Handler passt, bekommt eine Warnung, falls er vertippt ist.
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

Optionale Parameter am Ende dürfen fehlen, aber nicht übersprungen werden: `/archive/{year?}/{month?}` kann keinen Monat ohne Jahr verlinken. Ein fehlender Parameter ist ein Typfehler und wirft einen Fehler, ebenso ein leerer. Genauso ein Wert mehr, als die Route Platzhalter hat, wie bei `route!`. Ein Parameter mit Modellfeld, `{post:slug}`, nimmt den Wert selbst: `show(post.slug)`.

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

Die Methode bestimmt allein die Funktion: Ein `_method` in einer Query oder einem Parameter fällt weg, weil das Framework es aus dem Query-String lesen und einen `POST` in eine andere Methode verwandeln würde.

Inertias `<Form>`, `useForm` und `router` nehmen die Funktion selbst: `<Form action={update(user.id)}>`.

## Seiten-Props

Die Props einer Seite sind ein Struct, eines je Seite. `#[derive(Page)]` nennt die Komponente der Seite, baut ihre Props Feld für Feld und meldet sie für `wayfinder:generate` an:

```rust,no_run
use laravel::inertia::Page;
# use laravel::prelude::route;
use laravel_rust_wayfinder::Page;
use serde::Serialize;
use ts_rs::TS;

#[derive(Serialize, TS)]
pub struct ListedUser {
    name: String,
    email: String,
    /// Nur ein Super-Administrator sieht die anderen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    is_super_admin: Option<bool>,
}

/// Die Benutzer, die ein Administrator bearbeiten darf.
#[derive(Page)]
#[page("users/Index")]
pub struct Index {
    users: Vec<ListedUser>,
    /// Wohin der Knopf für einen neuen Benutzer führt.
    create: String,
}

pub async fn index() -> laravel::Result<Page> {
    let users = Vec::new(); // …
    Ok(Index { users, create: route!(create)? }.render())
}
# async fn create() -> &'static str { "" }
```

Das Derive gibt dem Struct eigene `COMPONENT`, `into_props()` und `render()`, es gibt also keinen Trait zu importieren, und das Derive steht ohne Konflikt neben dem `Page` des Frameworks: Das eine ist ein Makro, das andere ein Typ. Eine Seite ohne Props ist ein Unit-Struct: `#[derive(Page)] #[page("Home")] struct Home;`.

`wayfinder:generate` schreibt `resources/js/wayfinder/pages.ts`: einen Typ je Seite, benannt nach ihrer Komponente, die Typen, die ihre Props nutzen, und `PageProps`, das die Props einer Seite über ihre Komponente findet:

```ts
export type ListedUser = { name: string, email: string, 
/**
 * Nur ein Super-Administrator sieht die anderen.
 */
is_super_admin?: boolean | null, };

/** Die Benutzer, die ein Administrator bearbeiten darf. */
export type UsersIndex = {
    users: Array<ListedUser>;
    /** Wohin der Knopf für einen neuen Benutzer führt. */
    create: string;
};
```

```tsx
import { type PageProps } from '@/wayfinder/pages';

export default function Index({ users, create }: PageProps<'users/Index'>) { … }
```

Eine Prop, die ein Handler weglässt oder umbenennt, ist ein Compile-Fehler im Handler; eine, die die Seite noch unter dem alten Namen liest, ein Typfehler in der Seite. Auch die Komponente wird geprüft: Fehlt unter `resources/js/pages` die Seite zu einer Komponente, halten `wayfinder:generate` und `--check` an und nennen sie, statt dass die Seite in Produktion mit einem `500` scheitert.

### Was ein Feld sein darf

- Jeder Typ mit `Serialize` und `ts_rs::TS`: eigene mit `#[typescript]` (siehe unten) oder `#[derive(Serialize, TS)]` und die der Standardbibliothek (`String`, Zahlen, `bool`, `Option`, `Vec`, Maps). Die serde-Attribute `rename`, `rename_all`, `skip`, `flatten`, `tag` und `untagged` formen das TypeScript, wie sie das JSON formen.
- `i64` und `u64` sind `number`, wie JSON sie schickt, nicht `bigint` wie bei ts-rs üblich.
- Ein Feld mit `skip_serializing_if` ist in TypeScript nur mit `#[serde(default, skip_serializing_if = "..")]` oder `#[ts(optional)]` optional (`#[ts(optional_fields)]` am Struct für alle seine `Option`s); ohne beides hält ts-rs es für eines, das immer da ist.
- `laravel::time::Timestamp` und `laravel::numeric::Decimal` sind `string`, wie JSON sie schickt, auch in einer `Option`, einem `Vec` oder einer Map, in einem eigenen Typ, der `#[typescript]` statt `#[derive(TS)]` trägt. Direkt an einem Seiten-Struct gehen sie nicht, weil `#[derive(Page)]` kein `#[ts(..)]` nimmt: Leg sie in so einen Typ. ts-rs hat für sie kein `TS` (es unterstützt `jiff` 0.2, das Framework nutzt `jiff` 1), und nur ts-rs oder das Framework könnten eines ergänzen; deshalb schreibt `#[typescript]` an so ein Feld selbst `#[ts(as = "String")]`. Es erkennt sie am Namen und lässt jeden vom Compiler bestätigen: Ein eigener Typ namens `Timestamp` oder `Decimal` ist ein Compile-Fehler, bis du ihn mit `#[ts(as = "..")]` beschreibst. Ein Alias (`type When = Timestamp`) verdeckt den Namen; das Feld bleibt dann Sache von ts-rs und kompiliert wie bisher nicht: Nenn den Typ selbst, oder markier das Feld. Ein Feld, das schon sagt, wie es geschrieben wird – mit `#[ts(as)]`, `#[ts(type)]`, `#[serde(with)]` oder `#[serde(serialize_with)]` –, bleibt, wie es ist; ein als Sekunden geschickter Zeitpunkt bleibt also deine Sache. `laravel::str::Uuid` ist überall `string`, mit und ohne `#[typescript]`.

  ```rust,no_run
  use laravel::time::Timestamp;
  use laravel_rust_wayfinder::typescript;
  # use serde::Serialize;

  #[typescript]
  #[derive(Serialize)]
  pub struct ListedNote {
      title: String,
      updated_at: Timestamp,          // updated_at: string
      archived_at: Option<Timestamp>, // archived_at: string | null
  }
  ```

  Typen, die weiter `TS` ableiten und `#[ts(as = "String")]` von Hand tragen, funktionieren unverändert.
- ts-rs folgt nicht jedem serde-Attribut und schreibt dann ohne Warnung TypeScript, das nicht zum JSON passt: `#[serde(skip_serializing)]` (das Feld bleibt), `#[serde(rename(serialize = ".."))]` (der alte Name bleibt), `#[serde(serialize_with = "..")]` oder `with` (der eigene Typ des Feldes), `#[serde(into = "..")]` (die Felder des Structs). Sag ts-rs dasselbe: `#[ts(skip)]`, `#[ts(rename = "..")]`, `#[ts(as = "..")]`.
- `#[page(omit_if_none)]` an einem `Option<T>` lässt die Prop weg, wenn sie `None` ist, für eine Prop, die nur manche Benutzer sehen dürfen; die Seite bekommt `name?: T`.
- `Deferred<T>` wird gleich nach dem ersten Rendern geholt, wie Inertias Deferred Props; die Seite bekommt `name?: T`, bis es da ist:

```rust,no_run
use laravel_rust_wayfinder::{Deferred, Page};

#[derive(Page)]
#[page("Dashboard")]
pub struct Dashboard {
    greeting: String,
    visits: Deferred<u64>,
}

# async fn visits() -> laravel::Result<u64> { Ok(0) }
# fn dashboard(greeting: String) -> laravel::inertia::Page {
Dashboard { greeting, visits: Deferred::new(async move || visits().await).group("stats") }.render()
# }
```

`.group("..")` holt es mit den anderen seiner Gruppe, `.rescue()` lässt nur diese Prop weg, wenn sie scheitert.

### Gemeinsame Props

Die Props, die jede Seite aus deiner Inertia-Middleware bekommt, sind ein Struct mit `#[derive(SharedProps)]`. Ihr Typ heißt `SharedData`:

```rust,no_run
# use laravel::inertia::Props;
# use laravel_rust_wayfinder::SharedProps;
#[derive(SharedProps)]
pub struct Shared {
    name: String,
    sidebar_open: bool,
}

# fn package_props() -> Props { Props::new() }
# fn share(name: String, sidebar_open: bool) -> laravel::Result<Props> {
let mut shared = Shared { name, sidebar_open }.into_props();
shared.extend(package_props()); // die eines Pakets, etwa laravel_rust_localization::inertia::shared(&["app"])
Ok(shared)
# }
```

Sag Inertia einmal Bescheid, zusammen mit dem, was Pakete daneben beitragen:

```ts
import { type SharedData } from '@/wayfinder/pages';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: SharedData;
    }
}
```

### Namen

Zwei Typen mit einem TypeScript-Namen, zwei Seiten mit einer Komponente oder zwei `SharedProps` halten den Befehl an, bevor er schreibt, und er nennt beide. Ebenso ein Typ oder eine Seite, die heißt wie das, was die Datei selbst deklariert: `PageProps`, `PagePropsByComponent` und `SharedData`. Einen Typ benennst du mit `#[ts(rename = "..")]` um.

Ebenso hält ihn ein Seiten-Prop an, das heißt wie ein geteiltes Prop: Inertia legt die Props einer Seite über die geteilten, also bekäme die Seite ihr eigenes statt des geteilten, etwa die `links` einer Seite statt des Links zum Abmelden im Layout. Benenne das Prop der Seite um. Geteilt heißt: die Felder deines `#[derive(SharedProps)]`-Structs und `errors`, das Inertia jeder Seite mitgibt. Props, die deine Middleware neben dem Struct hinzufügt, etwa `locale`, `locales`, `localeSwitcher` und `translations` von laravel-rust-localization, kennt der Befehl nicht und prüft sie nicht.

### Warum ein Struct, und warum ts-rs

`props! {}` baut Props ohne Typ, also kann nichts sie beschreiben. Ein Struct beschreibt sie, und ein serialisierbares Struct ließe sich auch so rendern – dann bliebe die Komponente aber ein String, und kein Feld könnte nachgeladen werden. `#[derive(Page)]` baut die Props deshalb Feld für Feld. Das TypeScript der Typen, die die Props nutzen, kommt von [ts-rs](https://github.com/Aleph-Alpha/ts-rs), der verbreitetsten Crate dafür, stabil und MIT-lizenziert; diese Crate schreibt nur die Seitentypen, `SharedData` und `PageProps`.

ts-rs gehört zur öffentlichen API dieser Crate: Die Typen deiner Props implementieren sein `TS`, eine neue Hauptversion von ts-rs kommt also mit einer neuen Minor-Version dieser Crate.

Der Wayfinder-Entwurf des Frameworks selbst ([laravel/rust-framework#631](https://github.com/laravel/rust-framework/pull/631), offen) typisiert Modelle, Enums und Formulareingaben mit einem eigenen `#[derive(Wayfinder)]`, seit Dezember 2026 auch Seiten-Props und, mit `#[wayfinder(shared)]`, gemeinsame Props. Das Struct je Seite ist der Teil, der bleibt, wenn eine Anwendung dorthin wechselt: Nur das Derive an den Typen ihrer Props ändert sich.

## Seiten eines Builds

Inertia findet die Komponente einer Seite mit `import.meta.glob('./pages/**/*.tsx')`, das jede Datei unter `pages/` bündelt, ob das Programm sie rendert oder nicht. Eine Anwendung, deren Cargo-Features Teile samt Handlern und Seiten weglassen, kann stattdessen aus dem auflösen, was das Programm rendert: Mit `with_page_modules()` schreibt der Befehl auch `wayfinder/page-modules.ts`, einen Lader für jede Seite, jede beim ersten Besuch geladen.

```rust,no_run
use laravel::Application;
use laravel_rust_wayfinder::WayfinderServiceProvider;

Application::configure()
    .with_providers(|providers| {
        // Die Fehlerseite der Inertia-Middleware rendert ohne #[derive(Page)].
        providers.add(WayfinderServiceProvider::new().with_page_modules().with_page_without_props("Error"));
    });
```

```ts
import { createInertiaApp } from '@inertiajs/react';
import type { ComponentType } from 'react';
import { pageModules } from '@/wayfinder/page-modules';

const pages: Partial<Record<string, () => Promise<unknown>>> = pageModules;

createInertiaApp({
    resolve: async (name) => {
        const load = pages[name];
        if (!load) {
            throw new Error(`This build renders no page ${name}`);
        }
        const page = (await load()) as { default: ComponentType };

        return page.default;
    },
});
```

Die Datei hat eine Seite für jedes `#[derive(Page)]`, das das Programm enthält, aus der Anwendung und aus Paketen, und jede mit `with_page_without_props(..)` genannte Komponente, die keinen Props-Typ bekommt. Eine Seite, die der Build weglässt, steht weder in `pages.ts` noch in `page-modules.ts`; der Bundler lässt sie also samt allem weg, was nur sie importiert, und eine Typprüfung, die bei deinem Einstieg beginnt statt bei `pages/**`, sieht sie auch nicht. Eine mit `with_page_without_props(..)` genannte Komponente ohne Datei hält den Befehl an, wie die einer Seite. Ohne `with_page_modules()` oder `with_page_without_props(..)` wird die Datei nicht geschrieben, und eine aus einem früheren Lauf wird entfernt.

Alle Pakete und die Anwendung müssen eine Minor-Version dieses Crates nutzen: Jede Minor-Version sammelt ihre eigenen Seiten, und eine Seite, die mit einer anderen abgeleitet ist, fehlt in der Datei.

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
| `with_page_modules()` | aus | Schreibt auch `wayfinder/page-modules.ts`, siehe [Seiten eines Builds](#seiten-eines-builds). |
| `with_page_without_props("Error")` | keine | Eine Komponente, die die Anwendung ohne `#[derive(Page)]` rendert, für `page-modules.ts`; schaltet `with_page_modules()` ein. |

## Testen

Die erzeugten Dateien gehören zu deiner Anwendung: Teste deine Seiten mit ihnen, wie sie sind. In einem Rust-Test schlägt `app.command("wayfinder:generate --check").await.assert_successful()` fehl, wenn jemand eine Route geändert und das Erzeugen vergessen hat.

## Grenzen

- Ein Parameter nimmt einen Wert, kein Modell: `show(post.slug)` für `{post:slug}`, nicht `show(post)`.
- Die Props einer Seite sind ein Struct; eine Seite, die mit `props! {}` gerendert wird, bekommt keinen Typ.
- Lazy-, Optional- und Merge-Props haben noch keinen Feldtyp: Rendere eine solche Seite mit `props! {}`.
- Ein Handler mit mehr als einer URI bekommt keine Funktion, weil auch `route!` ihn nicht verlinken kann.
- `.form()` für eine `GET`-Route mit Query: Der Browser ersetzt den Query-String der Action durch die Formularfelder.

## Entwickeln

```sh
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
WAYFINDER_BLESS=1 cargo test --test generate --test pages   # die Fixtures nach einer gewollten Änderung neu schreiben
TRYBUILD=overwrite scripts/rust-like-ci.sh                  # die erwarteten Fehler der Derives neu schreiben, mit der Rust-Version der CI
npm ci && npm run check && npm test             # die Laufzeit: Typen, Format, Lint, Vitest
cargo deny check
scripts/rust-like-ci.sh                         # der Rust-Job der CI mit ihrer Rust-Version, in Docker
```

Die Tests brauchen keine Datenbank, keine `.env` und keinen Server. `tests/fixtures/route-urls.json` enthält die URLs, die `route!` des Frameworks für rund 400 Aufrufe der Fixture-Routen baut; die Tests der Laufzeit bauen dieselben Aufrufe mit den erzeugten Funktionen und müssen dieselben URLs oder Fehler bekommen.

## Lizenz

MIT. Siehe `LICENSE`.
