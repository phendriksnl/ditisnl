# ditisnl (gearchiveerd)

> **Gearchiveerd, opgevolgd door kaartpraat** ([kaartpraat.barfu.nl](https://kaartpraat.barfu.nl)).
> Deze repo blijft staan als naslag; er wordt niet meer aan gewerkt en er draait geen instantie meer.

Proof of concept van een interactieve kaart van Nederland met lagen, evenementen en regio-chat. Op de kaart zie je
waar iets gebeurt, klik je op een punt en meld je je aan; rond elk evenement en elke veiligheidsregio hangt een
Matrix-chatroom. Gebouwd op dezelfde stack als [p2000](https://github.com/phendriksnl/p2000): Rust, egui/WASM met
een `walkers`-kaart (PDOK-BRT), actix-web en SurrealDB. De PoC draaide tijdelijk op `ditisnl.barfu.nl`.

Er is geen afbeelding: de instantie is weggehaald en de opvolger ziet er anders uit.

## Functies (fase 1)

- kaart van Nederland (PDOK-BRT-tegels) met evenementen als markers, kleur per categorie;
- evenement plaatsen door op de kaart te klikken (titel, omschrijving, categorie, begin/eind);
- aanmelden (teller per evenement);
- regio afgeleid uit de plek met de veiligheidsregio-indeling uit `p2000-model`;
- "Open chat": `matrix.to`-link naar de room van het evenement of de regio;
- live-updates via WebSocket.

## Architectuur

```mermaid
flowchart LR
  ui["ditisnl-ui<br/>(egui/WASM, walkers-kaart)"] -- "REST /api/*" --> web["ditisnl-web<br/>(actix)"]
  web -- "WebSocket /api/live" --> ui
  web <--> db[("SurrealDB<br/>ns/db ditisnl")]
  pdok["PDOK-BRT-tegels"] --> ui
  ui -- "matrix.to-link" --> matrix["Matrix-homeserver<br/>(rooms per regio / evenement)"]
  model["ditisnl-model<br/>+ p2000-model (regio's)"] -.-> ui
  model -.-> web
```

## Projectstructuur

| Pad | Inhoud |
|---|---|
| `crates/ditisnl-model` | gedeelde typen (`Evenement`, `NieuwEvenement`, …), compileert ook naar WASM |
| `crates/ditisnl-web` | actix-server: API, WebSocket, opslag in SurrealDB (`db.rs`) |
| `crates/ditisnl-ui` | egui-frontend met kaart (`app.rs`, `geo.rs`), `web/index.html` |
| `scripts/build-ditisnl.sh` | frontend bouwen naar `dist/ditisnl` |
| `scripts/deploy-ditisnl.sh` | binary + frontend uitrollen naar een LXC |
| `docs/DITISNL.md` | visie, datamodel, API, lagen-spec, chatmodel en roadmap |

Afhankelijkheid: `p2000-model` uit [p2000](https://github.com/phendriksnl/p2000) (via git) voor de regio-indeling.

## Bouwen en uitrollen

```bash
nix shell nixpkgs#wasm-bindgen-cli_0_2_129 -c scripts/build-ditisnl.sh       # frontend -> dist/ditisnl
cargo zigbuild --release -p ditisnl-web --target x86_64-unknown-linux-musl    # server (x86_64-musl)
scripts/deploy-ditisnl.sh root@<host>                                          # binary + frontend, herstart ditisnl-web
```

De server leest zijn instellingen uit de omgeving of CLI-flags (`ditisnl-web --help`): `DITISNL_LISTEN`
(standaard `0.0.0.0:8090`), `DITISNL_DB`, `DITISNL_DB_USER`, `DITISNL_DB_PASS`, `DITISNL_STATIC`,
`DITISNL_HOMESERVER`. De NixOS-container en de systemd-unit stonden in de homelab-repo, niet hier.

## API

```
GET  /api/evenementen            # lijst
POST /api/evenement              # nieuw (titel, omschrijving, lat/lon, categorie, begin/eind)
GET  /api/evenement/{id}
POST /api/evenement/{id}/aanmelden
GET  /api/regios                 # regio's + hun Matrix-room
GET  /api/live      (WebSocket)  # nieuwe/gewijzigde evenementen
```

Zie [docs/DITISNL.md](docs/DITISNL.md) voor het volledige ontwerp, inclusief de geplande filters en fases 2 en 3.

## Licentie

MIT, zie [LICENSE](LICENSE).
