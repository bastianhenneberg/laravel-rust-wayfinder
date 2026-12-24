# Laravel Rust Wayfinder

Typisierte TypeScript-Funktionen für die Routen und Inertia-Seiten-Props von Anwendungen mit
[Laravel for Rust](https://github.com/laravel/rust-framework), im Stil von
[Laravel Wayfinder](https://github.com/laravel/wayfinder).

Das ist ein Community-Paket. Laravel stellt es nicht her, pflegt es nicht und befürwortet es nicht.

[![crates.io](https://img.shields.io/crates/v/laravel-rust-wayfinder.svg)](https://crates.io/crates/laravel-rust-wayfinder)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-wayfinder)](https://docs.rs/laravel-rust-wayfinder)
[![CI](https://github.com/bastianhenneberg/laravel-rust-wayfinder/actions/workflows/ci.yml/badge.svg)](https://github.com/bastianhenneberg/laravel-rust-wayfinder/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/crates/l/laravel-rust-wayfinder.svg)](LICENSE)

[English](README.md)

- **Typisierte Links.** `update(user.id)` ist `{ url: '/users/42', method: 'put' }`; `show()` ohne Benutzer ist ein
  Typfehler.
- **Typisierte Seiten-Props.** Die Props einer Seite sind ein Struct mit `#[derive(Page)]`: Der Compiler prüft den
  Handler, `tsc` die Seite.
- **Kleine Bundles.** Jeder Handler ist ein eigener Export, eine Seite bündelt also nur die Routen, die sie importiert.
- **Kodiert wie das Framework.** Parameter werden prozentkodiert, wie `route!` sie kodiert.
- **Nichts zusätzlich je Anfrage.** Das Paket fügt einen Konsolenbefehl hinzu; seine Derives bauen nur die Props, die
  ein Handler rendert.

## Schnellstart

Laravel for Rust 0.5 · Rust 1.99. Du brauchst TypeScript im Frontend und `ts-rs` 12 für Seiten-Props; kein npm-Paket.

```sh
cargo add laravel-rust-wayfinder
```

```rust
use laravel::Application;
use laravel_rust_wayfinder::WayfinderServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(WayfinderServiceProvider::new());
    });
```

```sh
laravel wayfinder:generate          # schreibt resources/js/actions und resources/js/wayfinder; einchecken
laravel wayfinder:generate --check  # in der CI: schlägt fehl, wenn sie veraltet sind
```

```tsx
import { Form, Link } from '@inertiajs/react';
import { show, update } from '@/actions/app/http/handlers/users';

<Link href={show.url(user.id)}>{user.name}</Link>;
<Form action={update(user.id)}>…</Form>;
```

Die [Anleitung auf docs.rs](https://docs.rs/laravel-rust-wayfinder) (auf Englisch) erklärt Parameter, Query-Strings,
Formulare, Seiten-Props, geteilte Props und die Seiten eines Builds mit Cargo-Features.

## Falls Laravel for Rust ein eigenes mitbringt

Für Laravel for Rust ist ein eigenes Wayfinder als Pull Request offen:
[laravel/rust-framework#631](https://github.com/laravel/rust-framework/pull/631), nicht gemergt. Bis eine Version es
enthält, ist dieses Paket eine Alternative. Der Entwurf kann sich noch ändern; nach heutigem Stand sieht der Umstieg so
aus:

- **Den Provider dieses Pakets im selben Schritt entfernen.** Der Befehl des Entwurfs heißt ebenfalls
  `wayfinder:generate`, und das Framework lässt einen später registrierten Befehl einen gleichnamigen ohne Warnung
  ersetzen.
- **Die Dateien löschen, die dieses Paket erzeugt hat**, `resources/js/actions` und seine Dateien in
  `resources/js/wayfinder`. Der Entwurf schreibt ebenfalls nach `resources/js/wayfinder`, auch bei jedem Start seines
  `serve`, und ersetzt nur Dateien, die mit seinem eigenen Kommentar beginnen: An der `index.ts` dieses Pakets bricht
  sein `wayfinder:generate` mit einem Fehler ab, und die übrigen Dateien blieben unbemerkt liegen.
- **Die Imports ändern.** Der Entwurf schreibt die Funktionen nach `@/wayfinder/http/handlers/…` statt nach
  `@/actions/app/http/handlers/…`. Die Funktionen behalten die Form `{ url, method }`.
- **Die Seiten-Structs und ihre Seiten ändern.** Der Entwurf typisiert Seiten-Props und geteilte Props mit eigenen
  Derives. Das Struct je Seite bleibt, aber ein Handler gibt es mit dem Namen der Komponente an `inertia::render`, und
  die Seite importiert seinen Typ aus der Datei des Handlers statt `PageProps` aus `@/wayfinder/pages`. Das Struct der
  geteilten Props bekommt `#[wayfinder(shared)]`, und `share` in der Middleware gibt es mit `into_props()` zurück.
- **ts-rs ersetzen.** Die Typen in den Props leiten `Wayfinder` des Entwurfs ab statt `ts_rs::TS`. Bei einem Typ aus
  einem anderen Crate, der nur `TS` hat, etwa hinter dem Feature `typescript` von laravel-rust-api-tokens,
  laravel-rust-permissions oder laravel-rust-mcp-access, muss zuerst dieses Crate nachziehen.
- **`mergeQuery` um `from` ergänzen.** Das des Entwurfs braucht die URL, aus der es liest. Aufrufe mit Parametern
  bleiben: Die Funktionen des Entwurfs nehmen wie die dieses Pakets einen Wert, `show(post.slug)`, ein Array oder ein
  Objekt, und zusätzlich das Modell selbst, `show(post)`.

Das CHANGELOG dieses Pakets wird sagen, wenn die Version des Frameworks erscheint und was dann noch zu tun ist.

## Stand

Früh und in Bewegung mit Laravel for Rust (0.x). Eine Minor-Version kann bestehenden Code brechen; jeder Bruch steht im
[CHANGELOG](CHANGELOG.md), mit den Schritten zum Umstieg. Sicherheitskorrekturen gibt es für die neueste Minor-Version:
Sicherheitslücken bitte vertraulich melden, wie in [SECURITY.md](SECURITY.md) beschrieben.

## Lizenz

MIT, siehe [LICENSE](LICENSE). Der Generator und seine TypeScript-Laufzeit sind aus einem früheren Wayfinder-Entwurf
für Laravel for Rust übernommen ([laravel/rust-framework#9](https://github.com/laravel/rust-framework/pull/9), MIT).
