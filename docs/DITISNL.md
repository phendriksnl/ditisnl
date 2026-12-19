# ditisnl — kaart van Nederland met lagen, evenementen en regio-chat

> **Gearchiveerd.** Dit was de proof of concept; het idee is verder uitgewerkt in **kaartpraat**
> ([kaartpraat.barfu.nl](https://kaartpraat.barfu.nl)). De instantie op `ditisnl.barfu.nl` is op 2026-12-04 weggehaald.
> Hieronder het oorspronkelijke ontwerp.

Proof of concept, voortbouwend op de p2000-stack (Rust + egui/WASM + walkers-kaart + actix + SurrealDB).
Werknaam **ditisnl**; voorlopig op `ditisnl.barfu.nl` (later evt. `ditisnl.nl`).

## Visie

Een interactieve kaart van Nederland waarop je **lagen** kunt aan/uitzetten (evenementen, categorieën, regio's,
postcodegebieden, …). Je ziet **waar iets gebeurt**, klikt op een punt en kunt je **aanmelden**. Rond elk
evenement en rond **regio's / postcodegebieden** hangt een **chatkanaal** (Matrix) waar je in belandt — een
moderne, gefedereerde variant op IRC: een room per regio, per postcodegebied, of specifieker per evenement.

## Techniekkeuze (zoals p2000)

- **Frontend:** Rust + `egui`/`eframe` naar **WebAssembly**, kaart via **`walkers`** met PDOK-BRT-tegels
  (EPSG:3857). Plugins voor markers/lagen/heatmap — hergebruik van de p2000-patronen (`Plugin`, `Projector`).
- **Backend:** Rust + **actix-web**, **SurrealDB** (ws-client), live updates via **WebSocket**; later **Zenoh**
  voor p2p-fanout tussen nodes en **AMQP** voor integraties/jobs (zie Roadmap).
- **Chat:** bestaande **Synapse** (`elementsynapse`, 10.10.20.74) als Matrix-homeserver; rooms per regio/postcode/
  evenement. PoC linkt via `matrix.to`/Element; later auto-aanmaken via de Synapse-admin-API.
- **Deploy:** NixOS-LXC op **slachtedyk** via `scripts/dienst.sh` uit de homelab-repo (CT 140-149), publiek via Caddy. SurrealDB in de
  container (nix-ld, zoals p2000) of de centrale server (10.10.30.118).

## Datamodel (SurrealDB, ns/db `ditisnl`)

```
evenement  { id, titel, omschrijving, lat, lon, categorie, begin, eind,
             regio, postcode, matrix_room, organisator, aanmeldingen: int, bron }
regio      { id (1-25 veiligheidsregio of eigen indeling), naam, matrix_room }
aanmelding { id, evenement, gebruiker, tijd }            # PoC: teller op evenement
laag       { id, naam, categorieën[], zichtbaar_standaard }
```

Regio-afleiding uit lat/lon hergebruikt de p2000-`regio`-heuristiek (grenzen in `p2000-model`), plus
postcode→gebied later (PDOK/CBS-postcodevlakken).

## API (PoC)

```
GET  /api/evenementen?laag=&regio=&na=&voor=     # lijst (met filter)
POST /api/evenement                               # nieuw (titel, omschr., lat/lon, categorie, begin/eind)
GET  /api/evenement/{id}
POST /api/evenement/{id}/aanmelden                # teller +1 (PoC); later Matrix-invite
GET  /api/regios                                  # regio's + hun matrix_room
GET  /api/live            (WebSocket)             # nieuwe/gewijzigde evenementen pushen
```

## Kaart-lagen & uitbreidingsspec

Een **laag** is een zelfstandige tekenbron op de kaart met eigen data en interactie. Een laag levert:
`punten()`/`vlakken()` (geo-features), een `kleur`/`icoon`, een `klik`-handler (detailpaneel) en optioneel een
`heatmap`-modus. Gepland/mogelijk:

1. **Evenementen** (kern): markers per categorie, klik → detail + aanmelden + chat.
2. **Regio's / postcodegebieden**: gekleurde vlakken; klik → regio-chat (room per gebied).
3. **Heatmap**: dichtheid van evenementen/activiteit (hergebruik p2000-warmtekaart-techniek: textuur + lineaire
   upscaling).
4. **Live-aanwezigheid**: wie is nu actief in welke regio-chat (Matrix presence) als gloed op de kaart.
5. **Externe bronnen**: open data als losse lagen (gemeente-evenementen, OV-verstoringen, weer/buienradar,
   P2000-incidenten als read-only laag).
6. **Gebruikerslagen**: zelf een laag/room aanmaken voor een buurt/thema.

Elke laag is een plugin met een vast contract, zodat uitbreiden = een nieuwe plugin toevoegen (zoals p2000's
`Grenzen`/`Markers`/`Warmtekaart`).

## Chatmodel (Matrix)

- **Regio-room**: `#ditisnl-<regio>:<homeserver>` (bijv. `#ditisnl-fryslan`). Postcode: `#ditisnl-pc-<pc4>`.
- **Evenement-room**: per evenement een eigen room; alias opgeslagen in `evenement.matrix_room`.
- **PoC**: "Open chat"-knop → `matrix.to`/Element-deeplink naar de room. Aanmelden kan de gebruiker uitnodigen.
- **Later**: rooms automatisch aanmaken en beheren via de Synapse-admin-API; evt. Matrix embedden (Element-widget)
  i.p.v. deeplink; presence op de kaart.

## Roadmap

- **Fase 1 (PoC, nu):** kaart + evenementenlaag (zien, klikken op kaart om te plaatsen, aanmelden), regio-chat-
  deeplinks, SurrealDB-opslag, live-WebSocket. Deploy op `ditisnl.barfu.nl`.
- **Fase 2:** postcode-/regiovlakken als laag, lagenpaneel, heatmap, auth (hergebruik Kanidm/Matrix-login).
- **Fase 3:** Matrix-rooms auto-aanmaken + embedden, presence-laag, Zenoh-fanout, AMQP-integraties, externe
  open-data-lagen, mobiele build (zelfde egui-codebase, zoals p2000 → Android).

## Status

Fase 1 is gebouwd en heeft gedraaid; daarna gearchiveerd ten gunste van kaartpraat. Code: `crates/ditisnl-model|web|ui`;
de NixOS-config (`nix/services/ditisnl.nix`) staat in de homelab-repo.
