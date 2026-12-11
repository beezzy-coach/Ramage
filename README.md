# 🐦 Ramage

> **Écouter la nature, capteur par capteur** : de petits enregistreurs posés dans les bois, les parcs et les jardins captent le paysage sonore. Ramage y repère les **chants d'oiseaux**, sépare les sons naturels du **bruit humain** et calcule des **indices de biodiversité sonore**, affichés sur une carte. Chaque indice repose sur une formule publique : pas de boîte noire.

**Ramage est un projet open source** développé ticket après ticket, avec une revue de code systématique.

Le squelette fonctionne déjà de bout en bout (capteurs simulés → API Rust → analyse audio → base → interface Vue). Les fonctionnalités manquantes sont marquées dans le code par :

```rust
// TODO: À implémenter par le développeur (RAM-0XX)
```

… et chaque `RAM-0XX` correspond à une User Story détaillée dans le [backlog du wiki](https://github.com/beezzy-coach/Ramage/wiki/Backlog) et à une **issue GitHub** suivie sur le **kanban du projet**.

> 💡 **Pas besoin de micro ni de matériel pour commencer.** Le moteur sait **fabriquer des paysages sonores de synthèse** (chœur de l'aube, trafic, vent) : les données de démo et le simulateur de capteurs les utilisent. Seuls les tickets embarqués (RAM-024) demandent une carte ESP32 ou RP2040.

---

## 🧱 Stack

| Couche | Techno |
|---|---|
| Moteur d'analyse | Rust, **sans aucune dépendance** (FFT, spectrogrammes, indices acoustiques, détection d'événements) |
| Backend | Rust, Axum 0.7, Tokio, SQLx |
| Base de données | PostgreSQL 16 (migrations SQLx) |
| Frontend | Vue 3, TypeScript, Vite, Vue Router, MapLibre GL |
| Capteurs | Simulateur Rust ; firmware Rust embarqué à venir (RAM-024) |
| Tests | `cargo test` (tests unitaires + doctests), CI GitHub Actions |
| Infra locale | Docker Compose |

## 🚀 Démarrage rapide

**Prérequis :** [Docker Desktop](https://www.docker.com/products/docker-desktop/) et Git. C'est tout.

```bash
git clone https://github.com/beezzy-coach/Ramage.git
cd Ramage
cp .env.example .env
docker compose up --build
```

> ⏳ Le **premier** démarrage compile l'API Rust (quelques minutes), puis génère 14 jours de données de démo (environ une minute). Les démarrages suivants sont rapides.

Puis ouvrir :

| Service | URL |
|---|---|
| 🖥️ Application | http://localhost:5173 |
| 🔌 API — santé | http://localhost:8000/health |
| 📍 API — capteurs | http://localhost:8000/api/sensors |
| 📈 API — indices journaliers | http://localhost:8000/api/sensors/1/daily?days=14 |
| 🗄️ Adminer (UI SQL) | http://localhost:8080 — système *PostgreSQL*, serveur `db`, utilisateur/mot de passe/base `ramage` |

Au démarrage, l'API applique les migrations et injecte les **données de démo** : 5 capteurs fictifs (forêt, parc, jardin) et un enregistrement toutes les 2 heures sur 14 jours. Les sons des dernières 24 heures sont conservés : on peut les **écouter** et voir leur **spectrogramme**.

### Simuler des capteurs en direct

```bash
docker compose --profile simulation up
```

Chaque capteur envoie alors un nouvel enregistrement de 30 secondes toutes les 5 minutes (`RAMAGE_INTERVAL_S` dans `.env`).

### Sans Docker (optionnel)

```bash
# Terminal 1 — base de données seule
docker compose up db

# Terminal 2 — API (Rust stable : https://rustup.rs)
cargo run -p ramage-api

# Terminal 3 — frontend
cd frontend
npm install
npm run dev
```

> 💡 Si l'API n'est pas joignable, le frontend affiche des **données factices** (avec un bandeau d'avertissement) : vous pouvez travailler sur l'interface seule.

### Commandes utiles

```bash
cargo test -p ramage-engine                       # tests du moteur (aucune base nécessaire)
cargo test --workspace -- --include-ignored       # inclut les tests des tickets pas encore faits
cargo fmt --all && cargo clippy --workspace -- -D warnings   # format + lint
cargo run -p ramage-sensor-sim -- --out ./sons    # génère des WAV de synthèse à écouter
cd frontend && npm run build                      # build de production du front
docker compose down -v                            # tout arrêter ET effacer la base
```

## 📚 Documentation

Toute la documentation du projet vit dans le **[wiki](https://github.com/beezzy-coach/Ramage/wiki)**. Chaque membre de l'équipe peut la compléter et la corriger directement, sans passer par une Pull Request (règles dans [CONTRIBUTING.md](CONTRIBUTING.md#documentation-wiki)).

| Page du wiki | Contenu |
|---|---|
| [Cahier des charges](https://github.com/beezzy-coach/Ramage/wiki/Cahier-des-charges) | Personas, règles métier, périmètre, glossaire |
| [Indices acoustiques](https://github.com/beezzy-coach/Ramage/wiki/Indices-acoustiques) | ACI, NDSI, BI, détection d'événements : formules et références — **à lire avant tout ticket d'analyse** |
| [Architecture technique](https://github.com/beezzy-coach/Ramage/wiki/Architecture) | Modèle de données, API, arborescence, configuration |
| [Maquettes](https://github.com/beezzy-coach/Ramage/wiki/Maquettes) | Description des écrans à maquetter |
| [Backlog](https://github.com/beezzy-coach/Ramage/wiki/Backlog) | User Stories classées par difficulté |
| [Contribuer](CONTRIBUTING.md) | Prendre un ticket, workflow Git, revue de code, documentation |

## ✅ Avancement

L'état des fonctionnalités (fait / à faire) est tenu à jour sur la [page d'accueil du wiki](https://github.com/beezzy-coach/Ramage/wiki), et le détail ticket par ticket dans les [issues](https://github.com/beezzy-coach/Ramage/issues).

## 💬 Communication

L'équipe échange dans **[Discussions](https://github.com/beezzy-coach/Ramage/discussions)** (annonces, questions techniques, entraide, idées, points hebdo, sondages). Commencez par le message de bienvenue épinglé et présentez-vous ! Les règles d'usage sont dans [CONTRIBUTING.md](CONTRIBUTING.md).

## 🤝 Contribuer

Lisez [CONTRIBUTING.md](CONTRIBUTING.md), choisissez un ticket 🟢 dans la colonne **À faire** du kanban et lancez-vous !

## 📄 Licence

Code sous licence MIT. Fond de carte © contributeurs [OpenStreetMap](https://www.openstreetmap.org/copyright).
